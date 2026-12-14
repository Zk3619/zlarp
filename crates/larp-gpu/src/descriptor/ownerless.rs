//! Immutable backing for ownerless views which cannot fit inside a record.
//!
//! The title copies records without calling us. No eviction can establish
//! that an old number has no readers. Evict only the RAM copy, never the
//! identity: generation zero names a process-lifetime append-only file row.
use super::View;
use std::collections::{BTreeMap, VecDeque};
use std::fs::{File, OpenOptions};
use std::io::{self, Read, Seek, SeekFrom, Write};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, OnceLock, RwLock};

const ROW: usize = 160;
const DEFAULT_LIMIT: usize = 65_536;
static STORE: OnceLock<Option<Store>> = OnceLock::new();

struct Store {
    backing: Mutex<Backing>,
    resident: RwLock<Resident>,
}

struct Backing {
    file: File,
    rows: u32,
}

struct Resident {
    limit: usize,
    by_view: BTreeMap<View, u32>,
    by_id: BTreeMap<u32, ResidentEntry>,
    fifo: VecDeque<u32>,
}

struct ResidentEntry {
    view: View,
    /// Atomic so read-side cache hits need not take the resident write lock.
    asked_again: AtomicBool,
}

fn temporary() -> io::Result<File> {
    use std::os::windows::fs::OpenOptionsExt;
    use std::sync::atomic::{AtomicU64, Ordering};
    static NEXT: AtomicU64 = AtomicU64::new(0);
    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos();
    for _ in 0..16 {
        let path = std::env::temp_dir().join(format!(
            "larp-views-{}-{stamp}-{}.tmp",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        // DELETE access and sharing allow Windows/Wine to delete the backing
        // file on process exit, including abnormal exit, without unlink races.
        match OpenOptions::new()
            .read(true)
            .write(true)
            .create_new(true)
            .access_mode(0xc001_0000)
            .share_mode(7)
            .custom_flags(0x0400_0100)
            .open(path)
        {
            Err(e) if e.kind() == io::ErrorKind::AlreadyExists => continue,
            result => return result,
        }
    }
    Err(io::Error::new(
        io::ErrorKind::AlreadyExists,
        "ownerless view file name exhausted",
    ))
}

// Shapes are immutable too. Stop admitting new inline shapes at the same
// resident budget; existing shapes still resolve without any eviction.
pub(super) fn shape_limit() -> usize {
    if limit() == 0 {
        super::SHAPES
    } else {
        limit().min(super::SHAPES)
    }
}
fn limit() -> usize {
    static LIMIT: OnceLock<usize> = OnceLock::new();
    *LIMIT.get_or_init(|| {
        std::env::var("LARP_OWNERLESS_VIEWS")
            .ok()
            .and_then(|s| s.trim().parse().ok())
            .unwrap_or(DEFAULT_LIMIT)
    })
}

fn store() -> Option<&'static Store> {
    STORE.get_or_init(|| {
        let limit = limit();
        if limit == 0 {
            None
        } else {
            match temporary() {
                Ok(file) => Some(Store::new(file, limit)),
                Err(e) => {
                    eprintln!(
                        "views          ownerless backing unavailable, keeping views in RAM: {e}"
                    );
                    None
                }
            }
        }
    }).as_ref()
}

pub(super) fn number(view: &View) -> Option<u32> {
    if !matches!(view, View::Constant(..) | View::Placed(..)) {
        return None;
    }
    let store = store()?;
    match store.number(view) {
        Ok(id) => Some(id),
        Err(e) => {
            static WARNED: std::sync::Once = std::sync::Once::new();
            WARNED.call_once(|| {
                eprintln!(
                    "views          ownerless backing write failed, keeping new views in RAM: {e}"
                )
            });
            None // The ordinary table is the correctness fallback, never recycle an old ID.
        }
    }
}

pub(super) fn get(id: u32) -> Option<View> {
    match store()?.get(id) {
        Ok(view) => Some(view),
        Err(e) => {
            static WARNED: std::sync::Once = std::sync::Once::new();
            WARNED.call_once(|| eprintln!("views          ownerless backing read failed: {e}"));
            None
        }
    }
}

impl Store {
    fn new(file: File, limit: usize) -> Self {
        Self {
            backing: Mutex::new(Backing { file, rows: 0 }),
            resident: RwLock::new(Resident {
                limit: limit.max(1),
                by_view: BTreeMap::new(),
                by_id: BTreeMap::new(),
                fifo: VecDeque::new(),
            }),
        }
    }
    fn number(&self, view: &View) -> io::Result<u32> {
        if let Some(id) = self
            .resident
            .read()
            .unwrap_or_else(|e| e.into_inner())
            .requested(view)
        {
            return Ok(id);
        }
        let mut backing = self.backing.lock().unwrap_or_else(|e| e.into_inner());
        // Another writer may have appended this view while we waited for I/O.
        if let Some(id) = self
            .resident
            .read()
            .unwrap_or_else(|e| e.into_inner())
            .requested(view)
        {
            return Ok(id);
        }
        let id = backing
            .rows
            .checked_add(1)
            .ok_or_else(|| io::Error::other("ownerless view IDs exhausted"))?;
        let bytes = encode(view)?;
        let offset = u64::from(backing.rows) * ROW as u64;
        backing.file.seek(SeekFrom::Start(offset))?;
        backing.file.write_all(&bytes)?;
        backing.rows = id; // Publish only complete rows. A failed append can be overwritten.
        self.resident
            .write()
            .unwrap_or_else(|e| e.into_inner())
            .cache(id, view.clone());
        Ok(id)
    }
    fn get(&self, id: u32) -> io::Result<View> {
        // Immutable rows let warm readers proceed concurrently, including while
        // a cache miss or append is blocked in filesystem/antivirus work. Never
        // hold a resident guard while acquiring the backing mutex or doing I/O.
        if let Some(view) = self
            .resident
            .read()
            .unwrap_or_else(|e| e.into_inner())
            .by_id
            .get(&id)
        {
            view.asked_again.store(true, Ordering::Relaxed);
            return Ok(view.view.clone());
        }
        let mut backing = self.backing.lock().unwrap_or_else(|e| e.into_inner());
        if id == 0 || id > backing.rows {
            return Err(io::Error::other("invalid ownerless view ID"));
        }
        if let Some(view) = self
            .resident
            .read()
            .unwrap_or_else(|e| e.into_inner())
            .by_id
            .get(&id)
        {
            view.asked_again.store(true, Ordering::Relaxed);
            return Ok(view.view.clone());
        }
        let mut bytes = [0; ROW];
        backing
            .file
            .seek(SeekFrom::Start(u64::from(id - 1) * ROW as u64))?;
        backing.file.read_exact(&mut bytes)?;
        let view = decode(&bytes)?;
        self.resident
            .write()
            .unwrap_or_else(|e| e.into_inner())
            .cache(id, view.clone());
        Ok(view)
    }
}

impl Resident {
    fn requested(&self, view: &View) -> Option<u32> {
        let id = *self.by_view.get(view)?;
        self.by_id
            .get(&id)
            .expect("resident view has an ID row")
            .asked_again
            .store(true, Ordering::Relaxed);
        Some(id)
    }

    fn cache(&mut self, id: u32, view: View) {
        if self.by_id.contains_key(&id) {
            return;
        }
        while self.fifo.len() >= self.limit {
            let old = self.fifo.pop_front().unwrap();
            let entry = self.by_id.get(&old).expect("FIFO ID has a resident row");
            if entry.asked_again.swap(false, Ordering::Relaxed) {
                self.fifo.push_back(old);
                continue;
            }
            let view = self.by_id.remove(&old).unwrap().view;
            if self.by_view.get(&view) == Some(&old) {
                self.by_view.remove(&view);
            }
        }
        self.by_view.insert(view.clone(), id);
        self.by_id.insert(
            id,
            ResidentEntry {
                view,
                asked_again: AtomicBool::new(false),
            },
        );
        self.fifo.push_back(id);
    }
}

#[cfg(test)]
mod resident_tests {
    use super::{Resident, View};
    use std::collections::{BTreeMap, VecDeque};

    fn resident(limit: usize) -> Resident {
        Resident {
            limit,
            by_view: BTreeMap::new(),
            by_id: BTreeMap::new(),
            fifo: VecDeque::new(),
        }
    }

    fn view(n: u64) -> View {
        View::Constant(0x1_0000 + n * 256, 256)
    }

    #[test]
    fn a_repeatedly_requested_view_gets_one_second_chance() {
        let mut resident = resident(4);
        for n in 0..4 {
            resident.cache(n + 1, view(u64::from(n)));
        }
        assert_eq!(resident.requested(&view(0)), Some(1));
        resident.cache(5, view(4));
        assert!(resident.by_id.contains_key(&1));
        assert!(!resident.by_id.contains_key(&2));
        assert_eq!(
            resident.fifo.iter().copied().collect::<Vec<_>>(),
            vec![3, 4, 1, 5]
        );
        assert!(
            !resident.by_id[&1]
                .asked_again
                .load(std::sync::atomic::Ordering::Relaxed)
        );
    }

    #[test]
    fn a_second_chance_is_consumed_before_a_later_eviction() {
        let mut resident = resident(2);
        resident.cache(1, view(0));
        resident.cache(2, view(1));
        assert_eq!(resident.requested(&view(0)), Some(1));
        resident.cache(3, view(2));
        assert!(!resident.by_id.contains_key(&1));
        resident.cache(4, view(3));
        assert!(!resident.by_id.contains_key(&2));
        assert!(resident.by_id.contains_key(&3));
        assert_eq!(resident.fifo.len(), 2);
    }
}

fn encode(view: &View) -> io::Result<[u8; ROW]> {
    let mut words = [0u32; 32];
    match view {
        View::Constant(address, size) => {
            words[..4].copy_from_slice(&[1, *address as u32, (*address >> 32) as u32, *size]);
        }
        View::Placed(unordered, resource, desc) => {
            words[0] = 2;
            words[1] = u32::from(*unordered);
            words[2..16].copy_from_slice(resource);
            words[16..].copy_from_slice(desc);
        }
        _ => return Err(io::Error::other("resource-owned view in ownerless store")),
    }
    let mut bytes = [0; ROW];
    for (word, dest) in words.iter().zip(bytes[..128].chunks_exact_mut(4)) {
        dest.copy_from_slice(&word.to_le_bytes());
    }
    let hash = blake3::hash(&bytes[..128]);
    bytes[128..].copy_from_slice(hash.as_bytes());
    Ok(bytes)
}

fn decode(bytes: &[u8; ROW]) -> io::Result<View> {
    if blake3::hash(&bytes[..128]).as_bytes() != &bytes[128..] {
        return Err(io::Error::other("corrupt ownerless view row"));
    }
    let words: [u32; 32] =
        std::array::from_fn(|i| u32::from_le_bytes(bytes[i * 4..i * 4 + 4].try_into().unwrap()));
    match words[0] {
        1 => Ok(View::Constant(
            u64::from(words[1]) | u64::from(words[2]) << 32,
            words[3],
        )),
        2 if words[1] <= 1 => Ok(View::Placed(
            words[1] != 0,
            words[2..16].try_into().unwrap(),
            words[16..].try_into().unwrap(),
        )),
        _ => Err(io::Error::other("unknown ownerless view row kind")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn cached_draw_reads_complete_while_backing_file_is_busy() {
        let store = Store::new(temporary().unwrap(), 2);
        let view = View::Placed(true, [0x1234; 14], [0x5678; 16]);
        let id = store.number(&view).unwrap();
        // Model a cold reader/producer stalled with the shared file cursor.
        // The same Store::get used by descriptor::view_at must still serve
        // cached draw reads, without increasing the resident budget.
        let backing = store.backing.lock().unwrap();
        std::thread::scope(|scope| {
            let (done, received) = std::sync::mpsc::channel();
            for _ in 0..8 {
                let (store, view, done) = (&store, &view, done.clone());
                scope.spawn(move || {
                    for _ in 0..128 {
                        assert_eq!(store.get(id).unwrap(), *view);
                        assert_eq!(store.number(view).unwrap(), id);
                    }
                    done.send(()).unwrap();
                });
            }
            let completed = (0..8).all(|_| {
                received
                    .recv_timeout(std::time::Duration::from_secs(2))
                    .is_ok()
            });
            drop(backing); // Also release on failure, so joining cannot deadlock.
            assert!(
                completed,
                "warm descriptors waited for unrelated backing I/O"
            );
        });
    }

    #[test]
    fn concurrent_readers_keep_old_ids_valid_during_eviction_and_append() {
        let store = Store::new(temporary().unwrap(), 2);
        let views = (0..8)
            .map(|i| View::Constant(0x1000 + i * 256, 256))
            .collect::<Vec<_>>();
        let ids = views
            .iter()
            .map(|v| store.number(v).unwrap())
            .collect::<Vec<_>>();
        std::thread::scope(|scope| {
            for worker in 0..8 {
                let (store, views, ids) = (&store, &views, &ids);
                scope.spawn(move || {
                    for round in 0..64 {
                        let index = (round + worker) % ids.len();
                        assert_eq!(store.get(ids[index]).unwrap(), views[index]);
                        let new = View::Constant(0x10000 + (worker * 64 + round) as u64 * 256, 256);
                        let id = store.number(&new).unwrap();
                        assert_eq!(store.get(id).unwrap(), new);
                    }
                });
            }
        });
        for (id, view) in ids.into_iter().zip(views) {
            assert_eq!(store.get(id).unwrap(), view);
        }
        let resident = store.resident.read().unwrap();
        assert!(
            resident.by_id.len() <= 2 && resident.by_view.len() <= 2 && resident.fifo.len() <= 2
        );
    }

    #[test]
    fn concurrent_numbering_publishes_one_complete_row_for_a_resident_view() {
        let store = Store::new(temporary().unwrap(), 2);
        let start = std::sync::Barrier::new(8);
        std::thread::scope(|scope| {
            for _ in 0..8 {
                let (store, start) = (&store, &start);
                scope.spawn(move || {
                    start.wait();
                    let view = View::Constant(u64::MAX, u32::MAX);
                    for _ in 0..128 {
                        assert_eq!(store.number(&view).unwrap(), 1);
                        assert_eq!(store.get(1).unwrap(), view);
                    }
                });
            }
        });
        assert_eq!(store.backing.lock().unwrap().rows, 1);
    }

    #[test]
    fn old_copied_records_survive_eviction_and_repeated_reads() {
        let store = Store::new(temporary().unwrap(), 2);
        let first = View::Placed(true, [u32::MAX; 14], [0x12345678; 16]);
        let id = store.number(&first).unwrap();
        for address in 0..100 {
            store.number(&View::Constant(address, 42)).unwrap();
        }
        for _ in 0..3 {
            assert_eq!(store.get(id).unwrap(), first);
            let resident = store.resident.read().unwrap();
            assert!(resident.by_id.len() <= 2);
            assert!(resident.by_view.len() <= 2);
            assert!(resident.fifo.len() <= 2);
        }
        assert_eq!(store.number(&first).unwrap(), id);
        assert!(store.get(0).is_err());
        assert!(store.get(102).is_err());
    }
    #[test]
    fn rows_preserve_all_bits_and_reject_damage() {
        let view = View::Constant(u64::MAX, u32::MAX);
        let mut bytes = encode(&view).unwrap();
        assert_eq!(decode(&bytes).unwrap(), view);
        bytes[5] ^= 1;
        assert!(decode(&bytes).is_err());
        assert!(encode(&View::Shader(1, None)).is_err());
    }
}
