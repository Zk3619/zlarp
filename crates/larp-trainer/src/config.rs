//! Trainer menu preferences. F10 is reserved for the host's settings menu.

pub const DEFAULT_OPEN: u16 = 0x77; // F8
pub const DEFAULT_ACT: u16 = 0x75; // F6

/// Navigation, modifiers, and host shortcuts (F7/F9/F10) are never menu binds.
pub fn valid_key(key: u16) -> bool {
    matches!(key, 0x30..=0x39 | 0x41..=0x5a | 0x70..=0x87 | 0x2d)
        && !matches!(key, 0x76 | 0x78 | 0x79)
}

/// Named keys or the old WorldSmith hexadecimal virtual-key format.
pub fn parse_key(value: &str) -> Option<u16> {
    let text = value.trim().to_ascii_uppercase();
    let key = if text == "INSERT" || text == "INS" {
        0x2d
    } else if text.len() > 1 && text.starts_with('F') {
        let n = text[1..].parse::<u16>().ok()?;
        if !(1..=24).contains(&n) {
            return None;
        }
        0x6f + n
    } else if text.len() == 1 && text.as_bytes()[0].is_ascii_alphanumeric() {
        u16::from(text.as_bytes()[0])
    } else {
        u16::from_str_radix(text.strip_prefix("0X").unwrap_or(&text), 16).ok()?
    };
    valid_key(key).then_some(key)
}

pub fn key_name(key: u16) -> String {
    match key {
        0 => "None".into(),
        0x70..=0x87 => format!("F{}", key - 0x6f),
        0x30..=0x39 | 0x41..=0x5a => char::from_u32(key.into()).unwrap().to_string(),
        0x2d => "Insert".into(),
        _ => format!("0x{key:02X}"),
    }
}

/// Resolve both bindings together; an invalid/duplicate pair cannot hide the menu.
pub fn bindings(open: Option<&str>, act: Option<&str>) -> (u16, u16) {
    let open = open.and_then(parse_key).unwrap_or(DEFAULT_OPEN);
    let act = act.and_then(parse_key).unwrap_or(DEFAULT_ACT);
    if open == act {
        (DEFAULT_OPEN, DEFAULT_ACT)
    } else {
        (open, act)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn named_and_legacy_keys_keep_host_shortcuts_available() {
        for (text, key) in [
            ("F8", 0x77),
            ("77", 0x77),
            ("0x77", 0x77),
            ("Insert", 0x2d),
            ("k", 0x4b),
            ("F24", 0x87),
        ] {
            assert_eq!(parse_key(text), Some(key));
            assert_eq!(parse_key(&key_name(key)), Some(key));
        }
        for text in [
            "F0", "F25", "F7", "F9", "F10", "79", "Escape", "0x26", "Ctrl+F8", "",
        ] {
            assert_eq!(parse_key(text), None, "{text}");
        }
    }

    #[test]
    fn missing_invalid_or_colliding_bindings_have_reachable_defaults() {
        assert_eq!(bindings(None, None), (0x77, 0x75));
        assert_eq!(bindings(Some("F10"), Some("F3")), (0x77, 0x72));
        assert_eq!(bindings(Some("F6"), None), (0x77, 0x75));
        assert_eq!(bindings(Some("Insert"), Some("F6")), (0x2d, 0x75));
    }
}
