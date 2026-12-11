//! More recording threads than the title's build has: eight, or what
//! `LARP_SUBRENDER_WORKERS` asks (6 to 8; 5 leaves the title as it is).
//!
//! The title records its parallel render phases on five threads, a count
//! compiled into it: its per-thread data are static arrays of five (by the
//! index byte in the thread's TLS block) or six (by index + flag, the
//! render thread first), addressed from some four thousand instructions,
//! and a setter called off those threads changes all six elements with
//! code written out six times. What is done about each, before the title
//! runs (the arrays first, the count last):
//!
//! 1. Every such array is moved to memory near the image with room behind
//!    it, and every instruction that addresses it is aimed there
//!    (`larp_loader::move_data`, which finds them itself and refuses on
//!    a count the build's table does not give). The first elements stay as
//!    they are laid out, so the title's code for its own five is unchanged.
//! 2. An added thread gets an index byte the build never used
//!    (`larp_game::subrender`, `added`), so its elements lie in that
//!    room, and the title's indexed code serves it as written.
//! 3. The setters that change "all six" are detoured to a thunk that runs
//!    each again for every added element (`larp_loader`, `replay`), from
//!    the first start of the recording threads on.
//! 4. What the title counts or encodes by thread: the count itself, the
//!    index byte a thread is given, the waiter's tag in a task's budget
//!    word (the thread's number, so it stays in four bits), the ranks that
//!    have a page reservation, and the mask of slots its contexts take in
//!    the textures' state records (a byte: eight threads at most). A record
//!    has two pointers for each of five such slots; an added thread's are
//!    kept here, by the record's address (`track_cell`).
//! 5. Arrays inside objects (the particle manager's, the async queue's
//!    events, the render-phase objects' viewports): the object is made
//!    longer and the added elements lie behind its end, or the array is
//!    used at its end. Where the title builds or rewrites an array element
//!    by element, with code written out for five, the added elements are
//!    done right after its last (`larp_loader::call_after`): the same
//!    call, or a copy of the last element where the title makes them alike.
//!
//! Async compute is configured separately before queue creation. The title
//! has twelve context IDs (distinct from the eight recording-worker slots).
//! Until all context-indexed resource arrays are expanded, async compute
//! with an extended worker count is rejected before the title starts.
//!
//! After the arrays are moved, a step that fails leaves the title's count
//! at five: the moved arrays alone change nothing it does.

use std::sync::OnceLock;
use std::sync::atomic::{AtomicUsize, Ordering};

use larp_game::subrender::{Act, By, Fill, Subrender, Table};

/// The build's recording threads, and the elements it has by slot.
const BUILT: usize = 5;

struct Live {
    table: &'static Subrender,
    base: usize,
    /// Where each of the table's arrays is now.
    homes: Vec<usize>,
    /// The index bytes of the threads added.
    added: &'static [u8],
}

static LIVE: OnceLock<Live> = OnceLock::new();

/// The element of an added thread (its number among the added ones, its
/// index byte) in an array addressed by `by`.
fn element(by: By, k: usize, index: u8) -> usize {
    match by {
        By::Slot => index as usize + 1,
        By::Worker => index as usize,
        By::Thread | By::Rank => BUILT + k,
    }
}

/// The elements the build has in an array, and the elements it gets.
fn elements(by: By, highest: u8) -> (usize, usize) {
    match by {
        By::Slot => (BUILT + 1, highest as usize + 2),
        By::Worker => (BUILT, highest as usize + 1),
        By::Thread | By::Rank => (BUILT, 16),
    }
}

/// The bytes a moved array gets: every row where it is, and the last one
/// as long as the highest element needs.
fn room(t: &Table, highest: u8) -> usize {
    let (built, all) = elements(t.by, highest);
    t.len - built * t.stride + all * t.stride
}

impl Live {
    /// Calls `each` with the address of every added thread's element in
    /// every row of array `i`, and of the build's last element in that row.
    fn added_elements(&self, i: usize, mut each: impl FnMut(usize, usize)) {
        let t = &self.table.tables[i];
        let (built, _) = elements(t.by, 0);
        for &row in t.rows {
            let first = self.homes[i] + row;
            for (k, &index) in self.added.iter().enumerate() {
                each(
                    first + element(t.by, k, index) * t.stride,
                    first + (built - 1) * t.stride,
                );
            }
        }
    }
}

/// The pointers a texture's state record would hold for the queue slots
/// behind the build's five (two for each: `first_use_rec`, `worker_xrec`),
/// by the record's address. A record's cells are never taken away: the
/// title clears a record it allocates, and so are they then.
type TrackCells = [std::sync::atomic::AtomicU64; 6];
static TRACK: std::sync::RwLock<Option<std::collections::HashMap<usize, &'static TrackCells>>> =
    std::sync::RwLock::new(None);

/// Only cell addresses are cached, never their values. TRACK's allocations
/// live for the process: a title record reusing an address clears the same
/// cells in track_made, including cells already cached on other threads.
/// Fixed size avoids retaining an additional map per recording thread.
const TRACK_CACHE_SLOTS: usize = 256;

#[derive(Clone, Copy)]
struct CachedTrack {
    entry: usize,
    cells: &'static TrackCells,
}

struct TrackCache([std::cell::Cell<Option<CachedTrack>>; TRACK_CACHE_SLOTS]);

impl TrackCache {
    const fn new() -> Self {
        Self([const { std::cell::Cell::new(None) }; TRACK_CACHE_SLOTS])
    }

    fn index(entry: usize) -> usize {
        // Mix aligned record addresses; indexing by their low bits would
        // otherwise put regularly spaced texture records in the same slot.
        ((entry >> 4).wrapping_mul(0x9e37_79b9_7f4a_7c15) >> (usize::BITS - 8)) as usize
    }

    fn get(
        &self,
        entry: usize,
        resolve: impl FnOnce() -> Option<&'static TrackCells>,
    ) -> Option<&'static TrackCells> {
        let slot = &self.0[Self::index(entry)];
        if let Some(cached) = slot.get().filter(|cached| cached.entry == entry) {
            return Some(cached.cells);
        }
        // Misses are not cached: track_made can run before the first added
        // worker asks for this record and must not create cells of its own.
        let cells = resolve()?;
        slot.set(Some(CachedTrack { entry, cells }));
        Some(cells)
    }
}

thread_local! {
    static TRACK_CACHE: TrackCache = const { TrackCache::new() };
}

fn track_cells(entry: usize) -> &'static TrackCells {
    if let Some(cells) = TRACK
        .read()
        .unwrap_or_else(|e| e.into_inner())
        .as_ref()
        .and_then(|map| map.get(&entry))
    {
        return cells;
    }
    let mut map = TRACK.write().unwrap_or_else(|e| e.into_inner());
    map.get_or_insert_with(Default::default)
        .entry(entry)
        .or_insert_with(|| {
            Box::leak(Box::new(
                [const { std::sync::atomic::AtomicU64::new(0) }; 6],
            ))
        })
}

/// Where record `entry` keeps pointer `kind` (0, 1) of queue slot `slot`
/// (5 to 7).
extern "C" fn track_cell(
    entry: usize,
    slot: usize,
    kind: usize,
) -> *const std::sync::atomic::AtomicU64 {
    let at = ((slot - BUILT) * 2 + kind).min(5);
    TRACK_CACHE
        .with(|cache| &cache.get(entry, || Some(track_cells(entry))).unwrap()[at] as *const _)
}

/// After the title cleared a record it just allocated (`entry`).
fn track_made(entry: usize, _: usize) {
    TRACK_CACHE.with(|cache| {
        let cells = cache.get(entry, || {
            TRACK
                .read()
                .unwrap_or_else(|e| e.into_inner())
                .as_ref()
                .and_then(|map| map.get(&entry).copied())
        });
        if let Some(cells) = cells {
            for cell in cells {
                cell.store(0, Ordering::Relaxed);
            }
        }
    });
}

/// A view as the title keeps it (`rage_tex_view`): the texture at +8, the
/// range of its last transition at +0x12, its descriptor at +0x18.
#[repr(C, align(16))]
struct View([u8; 32]);

/// An added thread's views of the shadow maps' depth targets, by the row,
/// the thread and the target.
static SHADOW_VIEWS: std::sync::RwLock<
    Option<std::collections::HashMap<(usize, usize, usize), usize>>,
> = std::sync::RwLock::new(None);

/// The view of target `index` of the row at `row` for the thread whose
/// index byte is `scaled / 16`. The title's five views of a target differ
/// in nothing but the range each thread writes before it uses its own
/// (they have one descriptor), and a use begins and ends within one call
/// on one thread: an added thread's is a copy of the first thread's, taken
/// again at every use so that it follows the title's making the views anew.
extern "C" fn shadow_view(row: usize, scaled: usize, index: usize) -> usize {
    let key = (row, scaled >> 4, index);
    let known = SHADOW_VIEWS
        .read()
        .unwrap_or_else(|e| e.into_inner())
        .as_ref()
        .and_then(|map| map.get(&key).copied());
    let view = known.unwrap_or_else(|| {
        let mut map = SHADOW_VIEWS.write().unwrap_or_else(|e| e.into_inner());
        *map.get_or_insert_with(Default::default)
            .entry(key)
            .or_insert_with(|| Box::leak(Box::new(View([0; 32]))) as *mut View as usize)
    });
    unsafe {
        let first = *((*(row as *const usize) + index * 8) as *const usize);
        std::ptr::copy_nonoverlapping(first as *const u8, view as *mut u8, 32);
    }
    view
}

unsafe extern "C" {
    fn larp_shadow_view_r12();
    fn larp_shadow_view_r15();
    fn larp_track_load_first();
    fn larp_track_store_first();
    fn larp_track_clear_second();
    fn larp_track_load_second();
    fn larp_track_store_second();
    fn larp_track_clear_first();
}

// One routine for each of the six instructions (`track_slots`), called in
// its place: the instruction itself for a slot below five, else the same
// on the cell `track_cell` gives. `larp_track_cell` takes the record,
// the slot and the kind on the stack, returns the cell in rax and keeps
// every other register and the flags; the two that clear keep the flags
// themselves, the others stand before a `test` or a `cmp`.
std::arch::global_asm!(
    "
    .globl larp_track_cell
larp_track_cell:
    pushfq
    push rbp
    mov rbp, rsp
    push rcx
    push rdx
    push r8
    push r9
    push r10
    push r11
    lea rsp, [rsp - 0x80]
    and rsp, -16
    movups [rsp + 0x20], xmm0
    movups [rsp + 0x30], xmm1
    movups [rsp + 0x40], xmm2
    movups [rsp + 0x50], xmm3
    movups [rsp + 0x60], xmm4
    movups [rsp + 0x70], xmm5
    mov rcx, [rbp + 40]
    mov rdx, [rbp + 32]
    mov r8, [rbp + 24]
    call {cell}
    movups xmm0, [rsp + 0x20]
    movups xmm1, [rsp + 0x30]
    movups xmm2, [rsp + 0x40]
    movups xmm3, [rsp + 0x50]
    movups xmm4, [rsp + 0x60]
    movups xmm5, [rsp + 0x70]
    lea rsp, [rbp - 48]
    pop r11
    pop r10
    pop r9
    pop r8
    pop rdx
    pop rcx
    pop rbp
    popfq
    ret

    .globl larp_shadow_view
larp_shadow_view:
    pushfq
    push rbp
    mov rbp, rsp
    push rcx
    push rdx
    push r8
    push r9
    push r10
    push r11
    lea rsp, [rsp - 0x80]
    and rsp, -16
    movups [rsp + 0x20], xmm0
    movups [rsp + 0x30], xmm1
    movups [rsp + 0x40], xmm2
    movups [rsp + 0x50], xmm3
    movups [rsp + 0x60], xmm4
    movups [rsp + 0x70], xmm5
    mov rcx, [rbp + 40]
    mov rdx, [rbp + 32]
    mov r8, [rbp + 24]
    call {view}
    movups xmm0, [rsp + 0x20]
    movups xmm1, [rsp + 0x30]
    movups xmm2, [rsp + 0x40]
    movups xmm3, [rsp + 0x50]
    movups xmm4, [rsp + 0x60]
    movups xmm5, [rsp + 0x70]
    lea rsp, [rbp - 48]
    pop r11
    pop r10
    pop r9
    pop r8
    pop rdx
    pop rcx
    pop rbp
    popfq
    ret

    .globl larp_shadow_view_r12
larp_shadow_view_r12:
    pushfq
    cmp eax, 80
    jae 1f
    mov rax, [rax + rdx]
    mov r12, [rax + rcx*8]
    popfq
    ret
1:  push rdx
    push rax
    push rcx
    call larp_shadow_view
    lea rsp, [rsp + 24]
    mov r12, rax
    popfq
    ret

    .globl larp_shadow_view_r15
larp_shadow_view_r15:
    pushfq
    cmp eax, 80
    jae 1f
    mov rax, [rax + rdx]
    mov r15, [rax + rcx*8]
    popfq
    ret
1:  push rdx
    push rax
    push rcx
    call larp_shadow_view
    lea rsp, [rsp + 24]
    mov r15, rax
    popfq
    ret

    .globl larp_track_load_first
larp_track_load_first:
    cmp edi, 5
    jae 1f
    mov r12, [r13 + rdi*8]
    ret
1:  push rax
    push r13
    push rdi
    push 0
    call larp_track_cell
    lea rsp, [rsp + 24]
    mov r12, [rax]
    pop rax
    ret

    .globl larp_track_store_first
larp_track_store_first:
    cmp edi, 5
    jae 1f
    mov [r13 + rdi*8], r12
    ret
1:  push rax
    push r13
    push rdi
    push 0
    call larp_track_cell
    lea rsp, [rsp + 24]
    mov [rax], r12
    pop rax
    ret

    .globl larp_track_clear_second
larp_track_clear_second:
    pushfq
    cmp edi, 5
    jae 1f
    mov qword ptr [r13 + rdi*8 + 0x28], 0
    popfq
    ret
1:  push rax
    push r13
    push rdi
    push 1
    call larp_track_cell
    lea rsp, [rsp + 24]
    mov qword ptr [rax], 0
    pop rax
    popfq
    ret

    .globl larp_track_load_second
larp_track_load_second:
    cmp r12d, 5
    jae 1f
    mov rbx, [r14 + r12*8 + 0x28]
    ret
1:  push rax
    push r14
    push r12
    push 1
    call larp_track_cell
    lea rsp, [rsp + 24]
    mov rbx, [rax]
    pop rax
    ret

    .globl larp_track_store_second
larp_track_store_second:
    cmp r12d, 5
    jae 1f
    mov [r14 + r12*8 + 0x28], rbx
    ret
1:  push rax
    push r14
    push r12
    push 1
    call larp_track_cell
    lea rsp, [rsp + 24]
    mov [rax], rbx
    pop rax
    ret

    .globl larp_track_clear_first
larp_track_clear_first:
    pushfq
    cmp r12d, 5
    jae 1f
    mov qword ptr [r14 + r12*8], 0
    popfq
    ret
1:  push rax
    push r14
    push r12
    push 0
    call larp_track_cell
    lea rsp, [rsp + 24]
    mov qword ptr [rax], 0
    pop rax
    popfq
    ret
    ",
    cell = sym track_cell,
    view = sym shadow_view,
);

/// `frame_run_render_phases` as it was.
static RUN_PHASES: AtomicUsize = AtomicUsize::new(0);

/// In place of `frame_run_render_phases(list)`, whose first call makes the
/// recording threads: before that call, the added threads' elements of the
/// arrays marked so become copies of the build's last one (which no thread
/// has had for its own yet), their wait semaphores are made, and the
/// setters start to run for them too.
extern "system" fn run_phases(list: usize, b: usize, c: usize, d: usize) -> u64 {
    static FIRST: std::sync::Once = std::sync::Once::new();
    FIRST.call_once(|| {
        let Some(live) = LIVE.get() else { return };
        let s = live.table;
        for (i, t) in s.tables.iter().enumerate() {
            if t.fill == Fill::Copy {
                // SAFETY: elements of an array of ours, `stride` long each;
                // no thread has an added element's index yet.
                live.added_elements(i, |element, last| unsafe {
                    std::ptr::copy_nonoverlapping(last as *const u8, element as *mut u8, t.stride);
                    for &at in t.fix {
                        let pointer = (element + at) as *mut usize;
                        if let Some(inside) = pointer
                            .read()
                            .checked_sub(last)
                            .filter(|&inside| inside < t.stride)
                        {
                            pointer.write(element + inside);
                        }
                    }
                });
            }
        }
        // SAFETY: the title's own maker of these semaphores, on its render
        // thread; the table of handles is ours, 16 long.
        let create: extern "system" fn(u32) -> usize =
            unsafe { std::mem::transmute(live.base + s.semaphore_create) };
        live.added_elements(s.wait_semaphores, |element, _| unsafe {
            (element as *mut usize).write(create(0))
        });
        larp_loader::replay_for(live.added);
    });
    // SAFETY: the address the detour stored, of the function's moved start.
    let original: extern "system" fn(usize, usize, usize, usize) -> u64 =
        unsafe { std::mem::transmute(RUN_PHASES.load(Ordering::Acquire)) };
    original(list, b, c, d)
}

/// The function of `reset` as it was.
static RESET: AtomicUsize = AtomicUsize::new(0);

/// In place of the function that sets every element of an array to -1: the
/// function, then the same for the added threads' elements.
extern "system" fn reset(a: usize, b: usize, c: usize, d: usize) -> u64 {
    // SAFETY: the address the detour stored, of the function's moved start.
    let original: extern "system" fn(usize, usize, usize, usize) -> u64 =
        unsafe { std::mem::transmute(RESET.load(Ordering::Acquire)) };
    let result = original(a, b, c, d);
    if let Some(live) = LIVE.get() {
        let i = live.table.reset.1;
        let stride = live.table.tables[i].stride;
        // SAFETY: elements of an array of ours.
        live.added_elements(i, |element, _| unsafe {
            std::ptr::write_bytes(element as *mut u8, 0xFF, stride)
        });
    }
    result
}

/// After call `k` of `built`, whose rcx was `first`: the same for each
/// added thread's element, which lies as far behind the build's last as
/// its index says.
fn built(first: usize, k: usize) {
    let Some(live) = LIVE.get() else { return };
    let built = &live.table.built[k];
    let (count, _) = elements(built.by, 0);
    let rel = i32::from_le_bytes([
        built.call.bytes[1],
        built.call.bytes[2],
        built.call.bytes[3],
        built.call.bytes[4],
    ]);
    let callee = (live.base + built.call.rva + 5).wrapping_add_signed(rel as isize);
    for &row in built.rows {
        let last = first.wrapping_add_signed(row);
        for (k, &index) in live.added.iter().enumerate() {
            let added = match built.into {
                Some(table) => live.homes[table] + element(built.by, k, index) * built.stride,
                None => last + (element(built.by, k, index) - (count - 1)) * built.stride,
            };
            // SAFETY: an element of an array of ours, or of an object the
            // title allocated as long as `grown` says; the function is the
            // one the title's call names, which takes the element only.
            unsafe {
                match built.act {
                    Act::Call => {
                        let call: extern "system" fn(usize) -> usize = std::mem::transmute(callee);
                        call(added);
                    }
                    Act::Copy => std::ptr::copy_nonoverlapping(
                        last as *const u8,
                        added as *mut u8,
                        built.stride,
                    ),
                }
            }
        }
    }
}

/// The functions that make and that refresh the slots' viewports, as they
/// were.
static VIEWPORTS_CREATE: AtomicUsize = AtomicUsize::new(0);
static VIEWPORTS_REFRESH: AtomicUsize = AtomicUsize::new(0);

/// The added threads' viewports of the table of seven: allocated if the
/// build's last is and they are not, and its bytes.
fn slot_viewports() {
    let Some(live) = LIVE.get() else { return };
    let v = &live.table.slot_viewports;
    let table = live.homes[v.table] as *mut usize;
    // SAFETY: the table of ours, as long as the highest index needs; the
    // title's allocator, on a thread of the title's.
    unsafe {
        let last = table.add(BUILT + 1).read();
        if last == 0 {
            return;
        }
        let allocate: extern "system" fn(usize) -> usize =
            std::mem::transmute(live.base + v.allocate);
        for &index in live.added {
            // A thread's slot, and the one after it.
            for entry in [index as usize + 1, index as usize + 2] {
                let mut viewport = table.add(entry).read();
                if viewport == 0 {
                    viewport = allocate(v.size);
                    if viewport == 0 {
                        continue;
                    }
                }
                std::ptr::copy_nonoverlapping(last as *const u8, viewport as *mut u8, v.size);
                table.add(entry).write(viewport);
            }
        }
    }
}

extern "system" fn viewports_create(a: usize, b: usize, c: usize, d: usize) -> u64 {
    // SAFETY: the address the detour stored, of the function's moved start.
    let original: extern "system" fn(usize, usize, usize, usize) -> u64 =
        unsafe { std::mem::transmute(VIEWPORTS_CREATE.load(Ordering::Acquire)) };
    let result = original(a, b, c, d);
    slot_viewports();
    result
}

extern "system" fn viewports_refresh(a: usize, b: usize, c: usize, d: usize) -> u64 {
    // SAFETY: the address the detour stored, of the function's moved start.
    let original: extern "system" fn(usize, usize, usize, usize) -> u64 =
        unsafe { std::mem::transmute(VIEWPORTS_REFRESH.load(Ordering::Acquire)) };
    let result = original(a, b, c, d);
    slot_viewports();
    result
}

/// The particle manager's three arrays at its end: (offset, bytes, fill).
fn particle_arrays(s: &Subrender) -> ([(usize, usize, u8); 3], usize) {
    let all = *s.added.iter().max().unwrap_or(&0) as usize + 1;
    let mut at = s.particles.size;
    let arrays = s.particles.arrays.map(|(_, stride, fill)| {
        let array = (at, all * stride, fill);
        at += (all * stride).next_multiple_of(8);
        array
    });
    (arrays, at.next_multiple_of(16))
}

/// The particle manager's constructor as it was.
static PARTICLES: AtomicUsize = AtomicUsize::new(0);

/// In place of the particle manager's constructor: the constructor, then
/// the arrays at the object's end filled as it fills the build's.
extern "system" fn particles(this: usize, b: usize, c: usize, d: usize) -> usize {
    // SAFETY: the address the detour stored, of the function's moved start.
    let original: extern "system" fn(usize, usize, usize, usize) -> usize =
        unsafe { std::mem::transmute(PARTICLES.load(Ordering::Acquire)) };
    let result = original(this, b, c, d);
    if let Some(live) = LIVE.get() {
        for (at, bytes, fill) in particle_arrays(live.table).0 {
            // SAFETY: the object is allocated as long as these arrays need.
            unsafe { std::ptr::write_bytes((this + at) as *mut u8, fill, bytes) };
        }
    }
    result
}

/// The async queue's length with an event for every slot.
fn async_queue_size(s: &Subrender) -> usize {
    (s.async_queue.events_at + (*s.added.iter().max().unwrap_or(&0) as usize + 2) * 8)
        .next_multiple_of(16)
}

/// In place of the call of the async queue's constructor: the call, then
/// an event for every slot behind the build's six.
extern "system" fn async_queue(this: usize, b: usize, c: usize, d: usize) -> usize {
    let Some(live) = LIVE.get() else { return 0 };
    let q = &live.table.async_queue;
    let rel = i32::from_le_bytes([
        q.construct.bytes[1],
        q.construct.bytes[2],
        q.construct.bytes[3],
        q.construct.bytes[4],
    ]);
    let target = (live.base + q.construct.rva + 5).wrapping_add_signed(rel as isize);
    // SAFETY: the constructor the title's call names, and its own maker of
    // these events; the object is allocated as long as the events need.
    unsafe {
        let constructor: extern "system" fn(usize, usize, usize, usize) -> usize =
            std::mem::transmute(target);
        let result = constructor(this, b, c, d);
        let create: extern "system" fn() -> usize = std::mem::transmute(live.base + q.event_create);
        for slot in BUILT + 1..(async_queue_size(live.table) - q.events_at) / 8 {
            ((this + q.events_at + slot * 8) as *mut usize).write(create());
        }
        result
    }
}

/// `mov byte [rax + flag], 1` as the title has it, then the index byte:
/// the thread's number (sil) for the build's five, an added one's from
/// `added`, which are consecutive.
fn index_store_stub(s: &Subrender) -> Vec<u8> {
    let mut stub = s.index_store.old.to_vec();
    stub.extend([0x40, 0x80, 0xFE, BUILT as u8, 0x72, 0x04]); // cmp sil, 5; jb +4
    stub.extend([0x40, 0x80, 0xC6, s.added[0] - BUILT as u8]); // add sil, first - 5
    stub.extend([0x40, 0x88, 0xB0]); // mov [rax + index], sil
    stub.extend((s.index_at as u32).to_le_bytes());
    stub.push(0xC3);
    stub
}

/// `movzx r10d, byte [rax + index]` as the title has it, then the
/// thread's number from an added thread's index byte.
fn tag_stub(s: &Subrender) -> Vec<u8> {
    let mut stub = s.tag_index.old.to_vec();
    stub.extend([0x41, 0x80, 0xFA, s.added[0], 0x72, 0x04]); // cmp r10b, first; jb +4
    stub.extend([0x41, 0x83, 0xEA, s.added[0] - BUILT as u8]); // sub r10d, first - 5
    stub.push(0xC3);
    stub
}

/// Resolve one worker count for both the native async queue and the patched
/// recording pool. The title's async queue shares a fixed set of 12 context
/// IDs, so async compute is only safe with the five built-in workers.
pub fn selected_recording_workers(
    blake3_hex: &str,
    requested: Option<usize>,
    async_compute: bool,
) -> usize {
    let max = larp_game::hooks::hooks(blake3_hex)
        .and_then(|h| h.subrender)
        .map(|s| (BUILT + s.added.len().min(larp_loader::MAX_ADDED)).min(8))
        .unwrap_or(BUILT);
    let env = std::env::var("LARP_SUBRENDER_WORKERS").ok().and_then(|text| {
        match text.trim().parse::<usize>() {
            Ok(n) if (BUILT..=8).contains(&n) => Some(n.min(max)),
            _ => {
                tracing::warn!("recording threads: LARP_SUBRENDER_WORKERS={text} is invalid; using the F10 setting");
                None
            }
        }
    });
    effective_recording_workers(max, env.or(requested), async_compute)
}

fn effective_recording_workers(max: usize, requested: Option<usize>, async_compute: bool) -> usize {
    let desired = requested.unwrap_or(max).clamp(BUILT, max);
    if async_compute && desired > BUILT {
        tracing::warn!(
            "async compute needs 5 recording threads with this game build; using 5 instead of {desired}"
        );
        BUILT
    } else {
        desired
    }
}

#[cfg(test)]
mod worker_settings_tests {
    use super::{BUILT, effective_recording_workers};

    #[test]
    fn auto_uses_maximum_or_safe_async_count() {
        assert_eq!(effective_recording_workers(8, None, false), 8);
        assert_eq!(effective_recording_workers(8, None, true), BUILT);
    }

    #[test]
    fn async_compute_safely_clamps_explicit_worker_count() {
        assert_eq!(effective_recording_workers(8, Some(7), true), BUILT);
        assert_eq!(effective_recording_workers(8, Some(6), false), 6);
        assert_eq!(effective_recording_workers(7, Some(8), false), 7);
    }
}

fn async_initializer(site: &larp_game::subrender::Site, enabled: bool) -> Result<Vec<u8>, String> {
    // Guard the whole RIP-relative byte store, including its destination.
    if site.old.len() != 7 || site.old[..2] != [0xc6, 0x05] || site.old[6] != 1 {
        return Err("unrecognized async-compute initializer".into());
    }
    let displacement = i32::from_le_bytes(site.old[2..6].try_into().unwrap());
    let destination = (site.rva as i64 + 7 + i64::from(displacement)) as usize;
    if destination != 0xA94_3959 {
        return Err(format!(
            "unrecognized async-compute destination {destination:#x}"
        ));
    }
    let mut bytes = site.old.to_vec();
    bytes[6] = u8::from(enabled);
    Ok(bytes)
}

/// Apply the saved F10 choice to the actual native switch before any title code.
/// The settings-block field alone does not control native queue creation.
pub fn configure_async_compute(
    blake3_hex: &str,
    base: usize,
    enabled: bool,
    threads: usize,
) -> Result<(), String> {
    let Some(s) = larp_game::hooks::hooks(blake3_hex).and_then(|h| h.subrender) else {
        if enabled {
            return Err("no async-compute initializer is known for this game build".into());
        }
        tracing::info!("async compute: off (no initializer known for this game build)");
        return Ok(());
    };
    debug_assert!(!enabled || threads == BUILT);
    let bytes = async_initializer(&s.async_compute, enabled)?;
    // SAFETY: identified build, validated complete instruction and destination,
    // before hooks or any title code. Refuse rather than silently ignore F10.
    unsafe { larp_loader::patch(base + s.async_compute.rva, s.async_compute.old, &bytes) }
        .map_err(|e| format!("async-compute initializer not patched: {e}"))?;
    tracing::info!(
        "async compute: {} (saved F10 startup choice; recording workers {threads})",
        if enabled { "on" } else { "off" }
    );
    Ok(())
}

/// Gives the title in the image at `base` the recording threads
/// [`asked`] says, if it is a build we have the table
/// for. Call before any other hook is placed (a detour's moved
/// instructions would keep an address this aims elsewhere) and before the
/// title runs.
pub fn recording_threads(blake3_hex: &str, base: usize, threads: usize) {
    let Some(s) = larp_game::hooks::hooks(blake3_hex).and_then(|h| h.subrender) else {
        tracing::warn!(
            "hook: none for this build (recording threads); the title keeps its {BUILT}"
        );
        return;
    };
    // Eight at most: a recording thread's context takes a bit of a byte.
    if threads <= BUILT {
        return;
    }
    let added = &s.added[..threads - BUILT];
    let Some(tls) = larp_loader::title_tls_index() else {
        tracing::warn!(
            "recording threads: the title's TLS index is not known; the title keeps its {BUILT}"
        );
        return;
    };
    let highest = *s.added.iter().max().unwrap_or(&0);

    // 1. The arrays.
    let moved: Vec<larp_loader::Moved> = s
        .tables
        .iter()
        .map(|t| larp_loader::Moved {
            rva: t.rva as u32,
            len: t.len as u32,
            room: room(t, highest) as u32,
            sites: t.sites,
            extra: t.extra,
            fields: t.fields,
        })
        .collect();
    // SAFETY: the table is for this exact image (its hash), mapped at
    // `base`; no title code has run and no hook is placed.
    let homes = match unsafe { larp_loader::move_data(base, &moved) } {
        Ok(homes) => homes,
        Err(e) => {
            tracing::warn!(
                "recording threads: the title's arrays not moved: {e}; the title keeps its {BUILT}"
            );
            return;
        }
    };
    let sites: u32 = s.tables.iter().map(|t| t.sites).sum();
    tracing::debug!(
        "hook: recording threads: {} arrays moved, {sites} instructions aimed at them",
        s.tables.len()
    );
    let live = LIVE.get_or_init(|| Live {
        table: s,
        base,
        homes,
        added,
    });
    for (i, t) in s.tables.iter().enumerate() {
        if t.fill == Fill::Ones {
            // SAFETY: elements of an array of ours.
            live.added_elements(i, |element, _| unsafe {
                std::ptr::write_bytes(element as *mut u8, 0xFF, t.stride)
            });
        }
    }

    match place(s, base, tls, threads) {
        Ok(replayed) => tracing::info!(
            "recording threads: {threads} (index bytes {added:?} for the added ones), {replayed} setters reach each"
        ),
        Err(e) => tracing::warn!("recording threads: {e}; the title keeps its {BUILT}"),
    }
}

/// Steps 3 to 5, the count last: with any of them missing the title keeps
/// its five threads.
fn place(s: &'static Subrender, base: usize, tls: u32, threads: usize) -> Result<usize, String> {
    // SAFETY (every call below): the table is for this exact image (its
    // hash), mapped at `base`; each patch compares the bytes it replaces,
    // each detour decodes the function it is placed in, and no title code
    // runs yet.
    let patch = |what: &str, rva: usize, old: &[u8], new: &[u8]| unsafe {
        larp_loader::patch(base + rva, old, new)
            .map_err(|e| format!("{what} at title+{rva:#x} not patched: {e}"))
    };
    let ends = |starts: &[usize]| -> Result<Vec<(usize, usize)>, String> {
        let rvas: Vec<u32> = starts.iter().map(|&f| f as u32).collect();
        unsafe { larp_loader::function_ends(base, &rvas) }
            .iter()
            .zip(starts)
            .map(|(end, &start)| {
                end.map(|end| (base + start, base + end as usize))
                    .ok_or(format!("title+{start:#x} is no function of the image"))
            })
            .collect()
    };
    let detour =
        |what: &str, rva: usize, hook: usize, original: &AtomicUsize| -> Result<(), String> {
            let (start, end) = ends(&[rva])?[0];
            unsafe { larp_loader::detour_found(start, end, hook, original) }
                .map_err(|e| format!("{what} at title+{rva:#x} not placed: {e}"))
        };
    let with_last = |site: &larp_game::subrender::Site, last: &[u8]| -> Vec<u8> {
        let mut new = site.old.to_vec();
        let at = new.len() - last.len();
        new[at..].copy_from_slice(last);
        new
    };

    // 3. The setters.
    larp_loader::replay_bytes(tls, s.flag_at, s.index_at);
    let dirty = LIVE.get().map_or(0, |live| live.homes[s.dirty_words]);
    larp_loader::replay_dirty(std::array::from_fn(|row| {
        dirty + s.tables[s.dirty_words].rows[row]
    }));
    let starts: Vec<usize> = s.replay.iter().map(|&(start, _)| start).collect();
    let functions: Vec<(usize, usize, u32)> = ends(&starts)?
        .iter()
        .zip(s.replay)
        .map(|(&(start, end), &(_, dirty))| (start, end, dirty))
        .collect();
    let failed = unsafe { larp_loader::replay_install(&functions) };
    if let Some((at, e)) = failed.first() {
        return Err(format!(
            "{} of {} setters not detoured, the first at {at:#x}: {e}",
            failed.len(),
            s.replay.len()
        ));
    }

    // 5. Arrays inside objects, and elements the title constructs.
    let p = &s.particles;
    let (arrays, size) = particle_arrays(s);
    patch(
        "the particle manager's size",
        p.alloc.rva,
        p.alloc.old,
        &with_last(&p.alloc, &(size as u32).to_le_bytes()),
    )?;
    patch(
        "the particle manager's size",
        p.free.rva,
        p.free.old,
        &with_last(&p.free, &(size as u32).to_le_bytes()),
    )?;
    detour(
        "the particle manager's constructor",
        p.constructor,
        particles as *const () as usize,
        &PARTICLES,
    )?;
    for &(rva, array) in p.uses {
        patch(
            "a particle array's offset",
            rva,
            &(p.arrays[array].0 as u32).to_le_bytes(),
            &(arrays[array].0 as u32).to_le_bytes(),
        )?;
    }
    let q = &s.async_queue;
    let size = (async_queue_size(s) as u32).to_le_bytes();
    patch(
        "the async queue's size",
        q.alloc.rva,
        q.alloc.old,
        &with_last(&q.alloc, &size),
    )?;
    patch(
        "the async queue's size",
        q.free.rva,
        q.free.old,
        &with_last(&q.free, &size),
    )?;
    unsafe {
        larp_loader::call_site(
            base + q.construct.rva,
            &q.construct.bytes,
            async_queue as *const () as usize,
        )
    }
    .map_err(|e| format!("the async queue's constructor call not replaced: {e}"))?;
    for (k, b) in s.built.iter().enumerate() {
        unsafe { larp_loader::call_after(base + b.call.rva, &b.call.bytes, built, k) }
            .map_err(|e| format!("the call at title+{:#x} not replaced: {e}", b.call.rva))?;
    }
    for (site, size) in s.grown {
        patch(
            "an object's size",
            site.rva,
            site.old,
            &with_last(site, &size.to_le_bytes()),
        )?;
    }
    detour(
        "the slot viewports' maker",
        s.slot_viewports.create,
        viewports_create as *const () as usize,
        &VIEWPORTS_CREATE,
    )?;
    detour(
        "the slot viewports' refresh",
        s.slot_viewports.refresh,
        viewports_refresh as *const () as usize,
        &VIEWPORTS_REFRESH,
    )?;
    detour(
        "the reset of an array",
        s.reset.0,
        reset as *const () as usize,
        &RESET,
    )?;

    // 4. Counted or encoded by thread.
    unsafe { larp_loader::call_stub(base + s.tag_index.rva, s.tag_index.old, &tag_stub(s)) }
        .map_err(|e| {
            format!(
                "the waiter's tag at title+{:#x} not patched: {e}",
                s.tag_index.rva
            )
        })?;
    unsafe {
        larp_loader::call_stub(
            base + s.index_store.rva,
            s.index_store.old,
            &index_store_stub(s),
        )
    }
    .map_err(|e| {
        format!(
            "the index byte's store at title+{:#x} not patched: {e}",
            s.index_store.rva
        )
    })?;
    // Every rank the table of ours has an entry for; the title fills as
    // many as it has threads and the rest stay 0, which is what a rank
    // without an entry gets.
    for bound in &s.rank_bounds {
        patch(
            "a rank bound",
            bound.rva,
            bound.old,
            &with_last(bound, &[(BUILT + s.added.len() - 1) as u8]),
        )?;
    }
    let routines: [unsafe extern "C" fn(); 6] = [
        larp_track_load_first,
        larp_track_store_first,
        larp_track_clear_second,
        larp_track_load_second,
        larp_track_store_second,
        larp_track_clear_first,
    ];
    for (site, routine) in s.track_slots.iter().zip(routines) {
        // `jmp [rip]` and the routine's address: the title's call of the
        // stub goes on into the routine, which returns to the title.
        let mut stub = vec![0xFF, 0x25, 0, 0, 0, 0];
        stub.extend((routine as usize as u64).to_le_bytes());
        unsafe { larp_loader::call_stub(base + site.rva, site.old, &stub) }.map_err(|e| {
            format!(
                "a state record's slot at title+{:#x} not patched: {e}",
                site.rva
            )
        })?;
    }
    let views: [unsafe extern "C" fn(); 2] = [larp_shadow_view_r12, larp_shadow_view_r15];
    for (site, routine) in s.shadow_views.iter().zip(views) {
        let mut stub = vec![0xFF, 0x25, 0, 0, 0, 0];
        stub.extend((routine as usize as u64).to_le_bytes());
        unsafe { larp_loader::call_stub(base + site.rva, site.old, &stub) }.map_err(|e| {
            format!(
                "a shadow map's view at title+{:#x} not patched: {e}",
                site.rva
            )
        })?;
    }
    unsafe { larp_loader::call_after(base + s.track_made.rva, &s.track_made.bytes, track_made, 0) }
        .map_err(|e| {
            format!(
                "the state record's clearing at title+{:#x} not replaced: {e}",
                s.track_made.rva
            )
        })?;
    patch(
        "the contexts' slot mask",
        s.context_slots.rva,
        s.context_slots.old,
        &with_last(&s.context_slots, &[((1u32 << threads) - 1) as u8]),
    )?;
    detour(
        "frame_run_render_phases",
        s.run_phases,
        run_phases as *const () as usize,
        &RUN_PHASES,
    )?;
    patch(
        "the count",
        s.count.rva,
        s.count.old,
        &with_last(&s.count, &(threads as u32).to_le_bytes()),
    )?;
    Ok(s.replay.len())
}

#[cfg(test)]
mod async_tests {
    use super::*;

    #[test]
    fn async_initializer_changes_only_the_boolean_and_rejects_other_destinations() {
        let site = larp_game::subrender::Site {
            rva: 0x19F_4F78,
            old: &[0xc6, 0x05, 0xda, 0xe9, 0xf4, 0x08, 1],
        };
        for enabled in [false, true] {
            let bytes = async_initializer(&site, enabled).unwrap();
            assert_eq!(&bytes[..6], &site.old[..6]);
            assert_eq!(bytes[6], u8::from(enabled));
        }
        let wrong = larp_game::subrender::Site {
            rva: site.rva + 1,
            old: site.old,
        };
        assert!(async_initializer(&wrong, true).is_err());
        let short = larp_game::subrender::Site {
            rva: site.rva,
            old: &[0xc6, 0x05],
        };
        assert!(async_initializer(&short, false).is_err());
    }
}

#[cfg(test)]
mod track_tests {
    use super::*;

    fn record() -> usize {
        Box::leak(Box::new([0u64; 4])).as_ptr() as usize
    }

    #[test]
    fn collision_and_absent_record_never_return_another_records_cells() {
        let cache = TrackCache::new();
        let a = record();
        let b = std::iter::repeat_with(record)
            .find(|&b| TrackCache::index(a) == TrackCache::index(b))
            .unwrap();
        let ca = track_cells(a);
        let cb = track_cells(b);
        assert!(cache.get(a, || None).is_none());
        assert!(std::ptr::eq(cache.get(a, || Some(ca)).unwrap(), ca));
        assert!(std::ptr::eq(cache.get(b, || Some(cb)).unwrap(), cb));
        assert!(std::ptr::eq(cache.get(a, || Some(ca)).unwrap(), ca));
        assert!(std::ptr::eq(
            cache
                .get(a, || panic!("cache hit must not take the global lock"))
                .unwrap(),
            ca
        ));
        // A bounded cache: no heap allocation or growing per-thread map.
        assert!(std::mem::size_of::<TrackCache>() <= 8 * 1024);
    }

    #[test]
    fn cached_cells_follow_cross_thread_reset_and_record_address_reuse() {
        let entry = record();
        let cells = track_cells(entry);
        // Keep this thread's pointer cache populated throughout a reset on
        // another thread; cached values would be stale here.
        let first = track_cell(entry, 5, 0);
        assert_eq!(first, &cells[0] as *const _);
        std::thread::spawn(move || {
            for slot in 5..=7 {
                for kind in 0..=1 {
                    let cell = track_cell(entry, slot, kind);
                    // SAFETY: process-lifetime atomic cells returned by track_cell.
                    unsafe { &*cell }.store(0x1234, Ordering::Release);
                }
            }
            track_made(entry, 0);
        })
        .join()
        .unwrap();
        for slot in 5..=7 {
            for kind in 0..=1 {
                let at = (slot - 5) * 2 + kind;
                let cell = track_cell(entry, slot, kind);
                assert_eq!(cell, &cells[at] as *const _);
                // SAFETY: same process-lifetime atomic cells after reset.
                assert_eq!(unsafe { &*cell }.load(Ordering::Acquire), 0);
            }
        }
        cells[0].store(99, Ordering::Release);
        assert_eq!(unsafe { &*first }.load(Ordering::Acquire), 99);
    }

    #[test]
    fn concurrent_first_lookup_publishes_one_stable_cell_array() {
        let entry = record();
        let barrier = std::sync::Barrier::new(8);
        std::thread::scope(|scope| {
            let joins: Vec<_> = (0..8)
                .map(|_| {
                    let barrier = &barrier;
                    scope.spawn(move || {
                        barrier.wait();
                        track_cell(entry, 7, 1) as usize
                    })
                })
                .collect();
            let pointers: Vec<_> = joins.into_iter().map(|join| join.join().unwrap()).collect();
            assert!(pointers.iter().all(|&p| p == pointers[0]));
            assert_eq!(pointers[0], &track_cells(entry)[5] as *const _ as usize);
        });
    }

    #[test]
    #[ignore = "isolated lock/cache throughput experiment; run with --release --ignored --nocapture"]
    fn track_lookup_contention_benchmark() {
        use std::hint::black_box;
        use std::time::Instant;
        // Same opaque call boundary as the native hook, with its previous
        // global lookup. This measures lookup throughput, not game FPS.
        #[inline(never)]
        extern "C" fn shared(
            entry: usize,
            slot: usize,
            kind: usize,
        ) -> *const std::sync::atomic::AtomicU64 {
            &track_cells(entry)[((slot - BUILT) * 2 + kind).min(5)]
        }
        let entries: Vec<_> = (0..128).map(|_| record()).collect();
        for &entry in &entries {
            let _ = track_cells(entry);
        }
        for threads in [1, 3, 8] {
            for cached in [false, true, true, false] {
                let barrier = std::sync::Barrier::new(threads + 1);
                let started = Instant::now();
                std::thread::scope(|scope| {
                    for _ in 0..threads {
                        let barrier = &barrier;
                        let entries = &entries;
                        scope.spawn(move || {
                            barrier.wait();
                            let lookup: extern "C" fn(
                                usize,
                                usize,
                                usize,
                            )
                                -> *const std::sync::atomic::AtomicU64 =
                                black_box(if cached { track_cell } else { shared });
                            for i in 0..1_000_000 {
                                black_box(lookup(black_box(entries[i % entries.len()]), 7, i % 2));
                            }
                        });
                    }
                    barrier.wait();
                });
                eprintln!(
                    "track lookup: threads={threads} cached={cached} calls={} wall_ms={:.3}",
                    threads * 1_000_000,
                    started.elapsed().as_secs_f64() * 1000.
                );
            }
        }
    }
}
