//! Preserve key-down messages that begin and end between host polls.
use std::sync::atomic::{AtomicU64, Ordering};

pub(super) struct KeyEdges([AtomicU64; 4]);

impl KeyEdges {
    pub(super) const fn new() -> Self {
        Self([const { AtomicU64::new(0) }; 4])
    }

    pub(super) fn down(&self, vk: usize) {
        if (0x08..=0xfe).contains(&vk) && !(0x10..=0x12).contains(&vk) {
            self.0[vk / 64].fetch_or(1 << (vk % 64), Ordering::Relaxed);
        }
    }

    pub(super) fn take(&self) -> [u64; 4] {
        std::array::from_fn(|i| self.0[i].swap(0, Ordering::Relaxed))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_press_and_release_between_polls_is_reported_once() {
        let keys = KeyEdges::new();
        keys.down(0x20);
        keys.down(0xfe);
        assert_eq!(keys.take(), [1 << 32, 0, 0, 1 << 62]);
        assert_eq!(keys.take(), [0; 4]);
    }

    #[test]
    fn mouse_generic_modifiers_and_invalid_messages_are_not_keys() {
        let keys = KeyEdges::new();
        for key in [0, 1, 7, 0x10, 0x11, 0x12, 255, usize::MAX] {
            keys.down(key);
        }
        assert_eq!(keys.take(), [0; 4]);
    }
}
