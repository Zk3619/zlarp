//! Deferred objects remain owned until their submission fence completes.

pub(super) struct Queue<T> {
    entries: Vec<(u64, T)>,
    next: Option<u64>,
    #[cfg(test)]
    examined: usize,
}

impl<T> Queue<T> {
    pub const fn new() -> Self {
        Self {
            entries: Vec::new(),
            next: None,
            #[cfg(test)]
            examined: 0,
        }
    }

    pub fn push(&mut self, fence: u64, object: T) {
        self.entries.push((fence, object));
        self.next = Some(self.next.map_or(fence, |next| next.min(fence)));
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn take_ready(&mut self, finished: u64) -> Vec<T> {
        if self.next.is_none_or(|next| next > finished) {
            return Vec::new();
        }
        // Enqueue order need not be fence order. Extract eligible objects
        // stably, keeping pending storage and its allocation in place. Do
        // not run their destructors while the caller holds the queue lock.
        let mut next = None::<u64>;
        let done = self
            .entries
            .extract_if(.., |(fence, _)| {
                #[cfg(test)]
                {
                    self.examined += 1;
                }
                if *fence <= finished {
                    true
                } else {
                    next = Some(next.map_or(*fence, |next| next.min(*fence)));
                    false
                }
            })
            .map(|(_, value)| value)
            .collect();
        self.next = next;
        done
    }
}

#[cfg(test)]
mod tests {
    use super::Queue;

    #[test]
    fn incomplete_fences_are_not_rescanned_on_each_poll() {
        let mut queue = Queue::new();
        for i in 0..32_768 {
            queue.push(100, i);
        }
        for finished in 0..100 {
            assert!(queue.take_ready(finished).is_empty());
        }
        assert_eq!(queue.len(), 32_768);
        assert_eq!(
            queue.examined, 0,
            "an incomplete fence needs no object traversal"
        );
        assert_eq!(queue.take_ready(100), (0..32_768).collect::<Vec<_>>());
        assert_eq!(queue.len(), 0);
    }

    #[test]
    fn out_of_order_enqueues_preserve_eligibility_and_drop_order() {
        // Threads can read STARTED before taking the queue lock, so enqueue
        // order is not fence order. A late insertion may already be ready.
        let mut queue = Queue::new();
        queue.push(9, "first");
        queue.push(3, "second");
        queue.push(9, "third");
        queue.push(4, "fourth");
        assert_eq!(queue.take_ready(4), ["second", "fourth"]);
        queue.push(2, "late");
        assert_eq!(queue.take_ready(4), ["late"]);
        assert!(queue.take_ready(8).is_empty());
        assert_eq!(queue.take_ready(9), ["first", "third"]);
        queue.push(u64::MAX, "last");
        assert!(queue.take_ready(u64::MAX - 1).is_empty());
        assert_eq!(queue.take_ready(u64::MAX), ["last"]);
    }

    #[test]
    fn mixed_enqueue_and_completion_matches_the_original_policy() {
        let mut queue = Queue::new();
        let mut original = Vec::new();
        let mut seed = 0x1234_5678u64;
        for i in 0..50_000 {
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
            let fence = (seed >> 32) % 128;
            if seed & 3 != 0 {
                queue.push(fence, i);
                original.push((fence, i));
            } else {
                let (ready, pending): (Vec<_>, Vec<_>) =
                    original.into_iter().partition(|(at, _)| *at <= fence);
                original = pending;
                assert_eq!(
                    queue.take_ready(fence),
                    ready
                        .into_iter()
                        .map(|(_, value)| value)
                        .collect::<Vec<_>>()
                );
            }
            assert_eq!(queue.len(), original.len());
        }
        assert_eq!(
            queue.take_ready(u64::MAX),
            original
                .into_iter()
                .map(|(_, value)| value)
                .collect::<Vec<_>>()
        );
    }

    #[test]
    fn completing_a_subset_reuses_pending_storage() {
        let mut queue = Queue::new();
        queue.push(1, 1);
        queue.push(9, 2);
        let allocation = queue.entries.as_ptr();
        let capacity = queue.entries.capacity();
        assert_eq!(queue.take_ready(1), [1]);
        assert_eq!(queue.entries.as_ptr(), allocation);
        assert_eq!(queue.entries.capacity(), capacity);
        assert_eq!(queue.take_ready(9), [2]);
    }

    #[test]
    fn completion_actions_stay_owned_until_returned_batch_is_dropped() {
        use std::cell::RefCell;
        use std::rc::Rc;
        struct Action(u32, Rc<RefCell<Vec<u32>>>);
        impl Drop for Action {
            fn drop(&mut self) {
                self.1.borrow_mut().push(self.0);
            }
        }
        let dropped = Rc::new(RefCell::new(Vec::new()));
        let mut queue = Queue::new();
        queue.push(2, Action(1, dropped.clone()));
        queue.push(1, Action(2, dropped.clone()));
        let batch = queue.take_ready(1);
        assert!(dropped.borrow().is_empty());
        drop(batch);
        assert_eq!(*dropped.borrow(), [2]);
        assert_eq!(queue.len(), 1);
        drop(queue.take_ready(2));
        assert_eq!(*dropped.borrow(), [2, 1]);
    }
}
