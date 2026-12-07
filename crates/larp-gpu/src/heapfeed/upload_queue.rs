//! Reuse empty upload queues while producers fill the next batch.
//!
//! The caller holds the feed lock for these operations. Returned vectors
//! belong to the submitting thread; it drains resources outside that lock
//! before returning their storage. Only one empty spare is retained.

const KEEP_BYTES: usize = 256 << 10;

pub(super) struct UploadQueue<T> {
    pending: Vec<T>,
    spare: Vec<T>,
}

impl<T> UploadQueue<T> {
    pub(super) const fn new() -> Self {
        Self {
            pending: Vec::new(),
            spare: Vec::new(),
        }
    }

    pub(super) fn push(&mut self, value: T) {
        self.pending.push(value);
    }

    pub(super) fn last_mut(&mut self) -> Option<&mut T> {
        self.pending.last_mut()
    }

    pub(super) fn is_empty(&self) -> bool {
        self.pending.is_empty()
    }

    pub(super) fn take(&mut self) -> Vec<T> {
        std::mem::replace(&mut self.pending, std::mem::take(&mut self.spare))
    }

    /// Return whichever allocation is not retained, to free after unlocking.
    /// A nonempty batch is never retained or destroyed here, even in release.
    pub(super) fn recycle(&mut self, mut empty: Vec<T>) -> Vec<T> {
        if empty.is_empty()
            && empty.capacity().saturating_mul(std::mem::size_of::<T>()) <= KEEP_BYTES
            && empty.capacity() > self.spare.capacity()
        {
            std::mem::swap(&mut self.spare, &mut empty);
        }
        empty
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn alternating_submissions_reuse_both_allocations() {
        let mut queue = UploadQueue::new();
        let mut allocations = Vec::new();
        for round in 0..100 {
            for value in 0..1200u64 {
                queue.push(value);
            }
            let mut batch = queue.take();
            if round < 2 {
                allocations.push(batch.as_ptr());
            } else {
                assert_eq!(batch.as_ptr(), allocations[round % 2]);
            }
            assert!(batch.drain(..).eq(0..1200));
            drop(queue.recycle(batch));
        }
        assert_ne!(allocations[0], allocations[1]);
    }

    #[test]
    fn producers_after_take_cannot_change_the_taken_snapshot() {
        let mut queue = UploadQueue::new();
        queue.push(vec![1u8, 2, 3]);
        let mut first = queue.take();
        queue.push(vec![4u8, 5]);
        assert_eq!(first, [vec![1, 2, 3]]);
        first.clear();
        drop(queue.recycle(first));
        let mut second = queue.take();
        queue.push(vec![6u8]);
        assert_eq!(second, [vec![4, 5]]);
        second.clear();
        drop(queue.recycle(second));
        assert_eq!(queue.take(), [vec![6]]);
    }

    #[test]
    fn spare_retains_no_resource_references_and_rejects_large_storage() {
        use std::sync::Arc;
        let resource = Arc::new(1);
        let weak = Arc::downgrade(&resource);
        let mut queue = UploadQueue::new();
        queue.push(resource);
        let mut batch = queue.take();
        batch.clear();
        drop(queue.recycle(batch));
        assert!(weak.upgrade().is_none());
        assert!(queue.spare.is_empty());

        let mut bytes = UploadQueue::<u8>::new();
        let large = Vec::with_capacity(KEEP_BYTES + 1);
        let rejected = bytes.recycle(large);
        assert!(rejected.capacity() > KEEP_BYTES);
        assert_eq!(bytes.spare.capacity(), 0);
        let not_empty = bytes.recycle(vec![42]);
        assert_eq!(not_empty, [42]);
        assert_eq!(bytes.spare.capacity(), 0);
    }
}
