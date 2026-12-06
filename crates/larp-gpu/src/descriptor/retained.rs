//! Resource ownership for a descriptor slot, separate from its view bytes.

use std::sync::Mutex;

/// Returns only an actually displaced resource for deferred retirement.
/// `same` compares resource identity, not the descriptor's format or range.
pub(super) fn replace<T>(
    slot: &Mutex<Option<T>>,
    incoming: Option<T>,
    same: impl FnOnce(&T, &T) -> bool,
) -> Option<T> {
    let mut kept = slot.lock().unwrap_or_else(|e| e.into_inner());
    let unchanged = match (kept.as_ref(), incoming.as_ref()) {
        (Some(old), Some(new)) => same(old, new),
        (None, None) => true,
        _ => false,
    };
    if unchanged {
        // Keep the existing owning reference. The redundant incoming
        // reference is dropped after the local guard has been released.
        return None;
    }
    std::mem::replace(&mut *kept, incoming)
}

#[cfg(test)]
mod tests {
    use super::replace;
    use std::sync::{Arc, Mutex};

    #[test]
    fn repeated_descriptor_writes_do_not_retire_the_same_resource() {
        let resource = Arc::new(7);
        let slot = Mutex::new(Some(resource.clone()));
        for _ in 0..10_000 {
            assert!(replace(&slot, Some(resource.clone()), Arc::ptr_eq).is_none());
        }
        assert_eq!(Arc::strong_count(&resource), 2);
        // Different objects with the same contents still need retirement.
        let other = Arc::new(7);
        let displaced = replace(&slot, Some(other.clone()), Arc::ptr_eq).unwrap();
        assert!(Arc::ptr_eq(&displaced, &resource));
        assert!(Arc::ptr_eq(slot.lock().unwrap().as_ref().unwrap(), &other));
        assert!(Arc::ptr_eq(
            &replace(&slot, None, Arc::ptr_eq).unwrap(),
            &other
        ));
        assert!(replace(&slot, None, Arc::ptr_eq).is_none());
    }

    #[test]
    fn duplicate_reference_drops_after_unlocking_the_slot() {
        struct Reference(Arc<Mutex<Option<Reference>>>);
        impl Drop for Reference {
            fn drop(&mut self) {
                assert!(
                    self.0.try_lock().is_ok(),
                    "Release must not hold the descriptor lock"
                );
            }
        }
        let slot = Arc::new(Mutex::new(None));
        *slot.lock().unwrap() = Some(Reference(slot.clone()));
        assert!(
            replace(&slot, Some(Reference(slot.clone())), |a, b| Arc::ptr_eq(
                &a.0, &b.0
            ))
            .is_none()
        );
        drop(replace(&slot, None, |_, _| false));
    }
}
