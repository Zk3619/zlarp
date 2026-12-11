//! A small non-owning cache of copies already retained by a command list.
//! Publication and reset happen under the list's deferred lock. Entries
//! are hints only: a miss must consult the owning map before publication.

use std::sync::atomic::{AtomicUsize, Ordering};

#[derive(Default)]
pub(super) struct RecentHolds([AtomicUsize; 8]);

impl RecentHolds {
    #[inline]
    pub(super) fn contains(&self, id: u64, address: usize) -> bool {
        // Shadow IDs are sequential, immutable and already assigned at
        // creation. Addresses often share alignment/allocator size bits;
        // those bits must not decide which of these few slots they share.
        self.0[id as usize % self.0.len()].load(Ordering::Relaxed) == address
    }

    #[inline]
    pub(super) fn remember(&self, id: u64, address: usize) {
        self.0[id as usize % self.0.len()].store(address, Ordering::Relaxed);
    }

    pub(super) fn clear(&self) {
        for held in &self.0 {
            held.store(0, Ordering::Relaxed);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn aligned_repeated_bindings_do_not_reenter_the_owning_map() {
        let recent = RecentHolds::default();
        let mut owning_map = std::collections::HashSet::new();
        let mut slow_paths = 0;
        // Distinct live copies in a 512-byte allocator size class. All
        // eight used to collide despite fitting in the cache together.
        for _ in 0..100 {
            for id in 1..=8 {
                let address = 0x10000 + id as usize * 512;
                if !recent.contains(id, address) {
                    slow_paths += 1;
                    owning_map.insert(address);
                    recent.remember(id, address);
                }
            }
        }
        assert_eq!(owning_map.len(), 8);
        assert_eq!(slow_paths, 8, "only the first binding needs the owning map");
        assert_eq!(
            std::mem::size_of::<RecentHolds>(),
            8 * std::mem::size_of::<usize>()
        );
    }

    #[test]
    fn collisions_require_exact_pointer_and_reset_removes_every_hint() {
        let recent = RecentHolds::default();
        recent.remember(1, 0x10000);
        assert!(recent.contains(1, 0x10000));
        assert!(!recent.contains(9, 0x20000));
        recent.remember(9, 0x20000);
        assert!(recent.contains(9, 0x20000));
        assert!(!recent.contains(1, 0x10000));
        for id in 2..=8 {
            recent.remember(id, 0x10000 + id as usize * 512);
        }
        recent.clear();
        assert!(!recent.contains(9, 0x20000));
        for id in 2..=8 {
            assert!(!recent.contains(id, 0x10000 + id as usize * 512));
        }
    }
}
