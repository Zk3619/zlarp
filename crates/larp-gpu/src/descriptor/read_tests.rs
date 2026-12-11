use std::cell::{Cell, RefCell};
use std::sync::mpsc::{Sender, channel};
use std::time::Duration;

#[derive(Debug, PartialEq)]
enum Step {
    Slept { spins: u32, duration: Duration },
    Copied,
}

thread_local! {
    static SPINS: Cell<u32> = const { Cell::new(0) };
    static STEPS: RefCell<Option<Sender<(Step, Sender<()>)>>> = const { RefCell::new(None) };
    static AFTER_READ: RefCell<Option<Box<dyn FnOnce()>>> = const { RefCell::new(None) };
}

pub(super) fn after_next_read(f: impl FnOnce() + 'static) {
    AFTER_READ.set(Some(Box::new(f)));
}

// Only the instrumented reader pauses. Dropping the reply lets it continue.
fn pause_at(step: Step) {
    STEPS.with_borrow(|steps| {
        if let Some(steps) = steps {
            let (resume, wait) = channel();
            if steps.send((step, resume)).is_ok() {
                let _ = wait.recv();
            }
        }
    });
}

pub(super) fn spin_loop() {
    std::hint::spin_loop();
    SPINS.set(SPINS.get().saturating_add(1));
}

pub(super) fn sleep(duration: Duration) {
    std::thread::sleep(duration);
    pause_at(Step::Slept {
        spins: SPINS.replace(0),
        duration,
    });
}

pub(super) fn read_words<const N: usize>(handle: u64) -> [u32; N] {
    let words = super::read_words(handle);
    let after = AFTER_READ.take();
    if let Some(after) = after {
        after();
    }
    pause_at(Step::Copied);
    words
}

#[test]
fn contended_reader_retries_until_the_record_is_published() {
    #[repr(align(32))]
    struct Slot([u32; 8]);
    let mut slot = Slot([0; 8]);
    let record = &raw mut slot.0;
    let handle = record as u64;
    let first = [1; 8];
    let last = [2; 8];

    std::thread::scope(|scope| {
        let (steps, events) = channel();
        let next = || {
            events
                .recv_timeout(Duration::from_secs(10))
                .expect("reader did not reach checkpoint")
        };
        let writer = super::writing(handle);
        // SAFETY: this aligned slot outlives the reader; it has not started yet.
        unsafe { (*record)[0] = first[0] };
        let reader = scope.spawn(move || {
            STEPS.set(Some(steps));
            super::read_record::<8>(handle)
        });

        let (step, resume) = next();
        assert_eq!(
            step,
            Step::Slept {
                spins: super::READ_SPINS,
                duration: Duration::from_millis(1)
            }
        );
        // SAFETY: the reader is paused after sleeping. Finish the partial record.
        unsafe { record.write(first) };
        drop(writer);
        drop(resume);

        // Other tests may briefly write a different slot in the same stripe.
        let resume = loop {
            let (step, resume) = next();
            if step == Step::Copied {
                break resume;
            }
        };
        let writer = super::writing(handle);
        // SAFETY: the reader copied the first record and is paused before validation.
        unsafe { record.write(last) };
        drop(writer);
        drop(events);
        drop(resume);
        assert_eq!(reader.join().unwrap(), last);
    });
}

#[test]
fn ownerless_records_round_trip_without_becoming_resource_table_indices() {
    #[repr(align(32))]
    struct Slot([u32; 8]);
    let mut desc = [u32::MAX; 16];
    // Outside inline address space, without being a tagged mip handle.
    desc[10] = 0;
    desc[11] = 256;
    for view in [
        super::View::Constant(u64::MAX, u32::MAX),
        super::View::Placed(false, [123; 14], desc),
    ] {
        let [i, generation] = super::words_for(view.clone());
        assert_eq!(generation, 0);
        let slot = Slot([super::VIEW_TAG, i, generation, 0, 0, 0, 0, 0]);
        let copied = Slot(slot.0);
        assert!(super::entry_at(copied.0.as_ptr() as u64).is_none());
        assert_eq!(super::view_at(i, generation), Some(view));
    }
}

#[test]
fn snapshot_staged_and_view_projections_share_one_published_record() {
    #[repr(align(32))]
    struct Slot([u32; 8]);
    let mut slot = Slot([0; 8]);
    let handle = slot.0.as_mut_ptr() as u64;

    super::record(handle, super::View::Constant(0, 0));
    after_next_read(move || {
        // Publish a null shader view after the first copy. The protected read
        // must retry and every projection of its snapshot must describe this
        // same completed publication.
        super::record(handle, super::View::Shader(0, None));
    });

    let snapshot = super::Snapshot::read(handle);
    assert!(snapshot.staged().is_some());
    assert_eq!(snapshot.view(), Some(super::View::Shader(0, None)));
}
