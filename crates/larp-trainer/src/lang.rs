//! Compatibility adapter for the imported trainer's English source labels.
//! Language selection, fallback, catalogs and persistence belong to zlarp.
use std::cell::Cell;

include!("lang_messages.rs");

thread_local! {
    static ENGLISH: Cell<bool> = const { Cell::new(false) };
}

pub(crate) fn message_key(source: &str) -> Option<&'static str> {
    MESSAGES
        .binary_search_by_key(&source, |entry| entry.0)
        .ok()
        .map(|i| MESSAGES[i].1)
        .or_else(|| {
            CATALOG_MESSAGES
                .iter()
                .find(|entry| entry.0 == source)
                .map(|entry| entry.1)
        })
}

pub fn tr(source: &'static str) -> &'static str {
    if ENGLISH.with(Cell::get) {
        return source;
    }
    message_key(source)
        .and_then(larp_core::i18n::lookup)
        .unwrap_or(source)
}

// Search also accepts the original English vocabulary, without changing the
// process-wide language or disturbing another thread's F10 settings UI.
pub fn english<R>(f: impl FnOnce() -> R) -> R {
    struct Restore(bool);
    impl Drop for Restore {
        fn drop(&mut self) {
            ENGLISH.with(|value| value.set(self.0));
        }
    }
    let _restore = Restore(ENGLISH.with(|value| value.replace(true)));
    f()
}

pub fn active() -> bool {
    larp_core::i18n::language() != "en"
}

pub fn font(default: &'static str) -> &'static str {
    match larp_core::i18n::language() {
        "zh-CN" | "zh-TW" => "Microsoft YaHei UI",
        _ => default,
    }
}

pub fn name() -> &'static str {
    larp_core::i18n::language_name(larp_core::i18n::language()).unwrap_or("English")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn source_labels_resolve_to_sorted_central_message_ids() {
        for pair in MESSAGES.windows(2) {
            assert!(
                pair[0].0 < pair[1].0,
                "message source labels are not sorted: {:?} then {:?}",
                pair[0].0,
                pair[1].0
            );
        }
        for &(source, id) in MESSAGES {
            assert!(id.starts_with("trainer."));
            assert!(
                larp_core::i18n::lookup(id).is_some(),
                "{source}: missing {id}"
            );
            assert_eq!(english(|| tr(source)), source);
        }
        for &(source, id) in CATALOG_MESSAGES {
            assert!(id.starts_with("trainer.catalog_"));
            assert!(
                larp_core::i18n::lookup(id).is_some(),
                "{source}: missing {id}"
            );
            assert_eq!(english(|| tr(source)), source);
        }
    }

    #[test]
    fn english_search_scope_restores_after_unwinding() {
        let _ = std::panic::catch_unwind(|| english(|| panic!("search failed")));
        assert!(!ENGLISH.with(Cell::get));
    }
}
