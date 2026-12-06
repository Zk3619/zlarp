//! Immutable backing for ownerless views which cannot fit inside a record.
//!
//! The title copies records without calling us. No eviction can establish
//! that an old number has no readers. Evict only the RAM copy, never the
//! identity: generation zero names a process-lifetime append-only file row.
use super::View;
use std::collections::{BTreeMap, VecDeque};
use std::fs::{File, OpenOptions};
use std::io::{self, Read, Seek, SeekFrom, Write};
use std::sync::{Mutex, OnceLock};

const ROW: usize = 160;
const DEFAULT_LIMIT: usize = 65_536;
static STORE: OnceLock<Mutex<Option<Store>>> = OnceLock::new();

struct Store {
    file: File,
    rows: u32,
    limit: usize,
    by_view: BTreeMap<View, u32>,
    by_id: BTreeMap<u32, View>,
    fifo: VecDeque<u32>,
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

fn store() -> &'static Mutex<Option<Store>> {
    STORE.get_or_init(|| {
        let limit = limit();
        let store = if limit == 0 {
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
        };
        Mutex::new(store)
    })
}

pub(super) fn number(view: &View) -> Option<u32> {
    if !matches!(view, View::Constant(..) | View::Placed(..)) {
        return None;
    }
    let mut store = store().lock().unwrap_or_else(|e| e.into_inner());
    let store = store.as_mut()?;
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
    let mut store = store().lock().unwrap_or_else(|e| e.into_inner());
    match store.as_mut()?.get(id) {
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
            file,
            rows: 0,
            limit: limit.max(1),
            by_view: BTreeMap::new(),
            by_id: BTreeMap::new(),
            fifo: VecDeque::new(),
        }
    }
    fn cache(&mut self, id: u32, view: View) {
        if self.by_id.contains_key(&id) {
            return;
        }
        while self.fifo.len() >= self.limit {
            let old = self.fifo.pop_front().unwrap();
            let view = self.by_id.remove(&old).unwrap();
            if self.by_view.get(&view) == Some(&old) {
                self.by_view.remove(&view);
            }
        }
        self.by_view.insert(view.clone(), id);
        self.by_id.insert(id, view);
        self.fifo.push_back(id);
    }
    fn number(&mut self, view: &View) -> io::Result<u32> {
        if let Some(&id) = self.by_view.get(view) {
            return Ok(id);
        }
        let id = self
            .rows
            .checked_add(1)
            .ok_or_else(|| io::Error::other("ownerless view IDs exhausted"))?;
        let bytes = encode(view)?;
        self.file
            .seek(SeekFrom::Start(u64::from(self.rows) * ROW as u64))?;
        self.file.write_all(&bytes)?;
        self.rows = id; // Publish only complete rows. A failed append can be overwritten.
        self.cache(id, view.clone());
        Ok(id)
    }
    fn get(&mut self, id: u32) -> io::Result<View> {
        if id == 0 || id > self.rows {
            return Err(io::Error::other("invalid ownerless view ID"));
        }
        if let Some(view) = self.by_id.get(&id) {
            return Ok(view.clone());
        }
        let mut bytes = [0; ROW];
        self.file
            .seek(SeekFrom::Start(u64::from(id - 1) * ROW as u64))?;
        self.file.read_exact(&mut bytes)?;
        let view = decode(&bytes)?;
        self.cache(id, view.clone());
        Ok(view)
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
    fn old_copied_records_survive_eviction_and_repeated_reads() {
        let mut store = Store::new(temporary().unwrap(), 2);
        let first = View::Placed(true, [u32::MAX; 14], [0x12345678; 16]);
        let id = store.number(&first).unwrap();
        for address in 0..100 {
            store.number(&View::Constant(address, 42)).unwrap();
        }
        for _ in 0..3 {
            assert_eq!(store.get(id).unwrap(), first);
            assert!(store.by_id.len() <= 2);
            assert!(store.by_view.len() <= 2);
            assert!(store.fifo.len() <= 2);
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
