//! Display policy, separate from the HWND's frame and the picture's size.

/// Presentation mode. Exclusive fullscreen is a DXGI state; borderless is
/// a desktop-sized window using the same flip-model swap chain.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(u64)]
pub enum DisplayMode {
    #[default]
    Windowed = 0,
    Borderless = 1,
    Exclusive = 2,
}

impl DisplayMode {
    pub fn parse(value: &str) -> Option<Self> {
        match value.trim().to_ascii_lowercase().as_str() {
            "windowed" | "window" => Some(Self::Windowed),
            "borderless" | "borderless-fullscreen" | "borderless_fullscreen" => {
                Some(Self::Borderless)
            }
            "exclusive" | "fullscreen" => Some(Self::Exclusive),
            _ => None,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Windowed => "windowed",
            Self::Borderless => "borderless",
            Self::Exclusive => "exclusive",
        }
    }

    pub(crate) fn from_request(request: u64) -> Self {
        match request & 3 {
            1 => Self::Borderless,
            2 => Self::Exclusive,
            _ => Self::Windowed,
        }
    }

    pub(crate) fn next_request(previous: u64, mode: Self) -> u64 {
        // Upper half: explicit user selection. Lower half: focus events
        // and mode. DXGI can generate activation messages during a failed
        // transition; those must not defeat fallback or trigger retries.
        (previous & 0xffff_ffff_0000_0000).wrapping_add(1 << 32)
            | (previous & 0xffff_fffc)
            | mode as u64
    }

    pub(crate) fn fallback_request(request: u64, current: u64) -> Option<u64> {
        ((request >> 32) == (current >> 32)).then_some((current & !3) | Self::Borderless as u64)
    }

    pub(crate) fn toggled(self, last_fullscreen: Self) -> Self {
        if self == Self::Windowed {
            last_fullscreen
        } else {
            Self::Windowed
        }
    }
}

/// Operations that must stay ordered at a render boundary. The test
/// backend checks focus loss, DXGI's automatic exit, and rejected entry
/// without changing the user's desktop during unit tests.
pub(crate) trait Backend {
    type Error;
    fn fullscreen(&mut self) -> Result<bool, Self::Error>;
    fn prepare(&mut self);
    fn set_fullscreen(&mut self, exclusive: bool) -> Result<(), Self::Error>;
}

pub(crate) struct Transition {
    pub(crate) exclusive: bool,
    pub(crate) fallback: bool,
}

pub(crate) fn transition<B: Backend>(
    backend: &mut B,
    previous: bool,
    mode: DisplayMode,
    foreground: bool,
) -> Result<Transition, B::Error> {
    let wanted = mode == DisplayMode::Exclusive && foreground;
    let mut actual = backend.fullscreen()?;
    if actual != previous || actual != wanted {
        // This also catches an automatic DXGI exit on Alt+Tab. Buffers
        // must be resized even if no SetFullscreenState call is needed.
        backend.prepare();
        if actual != wanted {
            // The backend reports the driver error. The observed state,
            // rather than a success HRESULT alone, decides the outcome.
            let _ = backend.set_fullscreen(wanted);
            actual = backend.fullscreen()?;
        }
    }
    Ok(Transition {
        exclusive: actual,
        fallback: wanted && !actual,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Default)]
    struct Fake {
        actual: bool,
        reject: bool,
        calls: Vec<&'static str>,
    }

    impl Backend for Fake {
        type Error = ();
        fn fullscreen(&mut self) -> Result<bool, ()> {
            self.calls.push("query");
            Ok(self.actual)
        }
        fn prepare(&mut self) {
            self.calls.push("drain-and-resize");
        }
        fn set_fullscreen(&mut self, exclusive: bool) -> Result<(), ()> {
            self.calls.push(if exclusive { "enter" } else { "leave" });
            if self.reject {
                return Err(());
            }
            self.actual = exclusive;
            Ok(())
        }
    }

    #[test]
    fn exclusive_aliases_are_distinct_from_borderless() {
        assert_eq!(
            DisplayMode::parse(" FullScreen "),
            Some(DisplayMode::Exclusive)
        );
        assert_eq!(
            DisplayMode::parse("exclusive"),
            Some(DisplayMode::Exclusive)
        );
        assert_eq!(
            DisplayMode::parse("borderless-fullscreen"),
            Some(DisplayMode::Borderless)
        );
        assert_eq!(DisplayMode::parse("unknown"), None);
        for mode in [
            DisplayMode::Windowed,
            DisplayMode::Borderless,
            DisplayMode::Exclusive,
        ] {
            assert_eq!(DisplayMode::parse(mode.as_str()), Some(mode));
        }
    }

    #[test]
    fn drains_before_entering_and_verifies_the_driver_state() {
        let mut b = Fake::default();
        let t = transition(&mut b, false, DisplayMode::Exclusive, true).unwrap();
        assert!(t.exclusive && !t.fallback);
        assert_eq!(b.calls, ["query", "drain-and-resize", "enter", "query"]);
    }

    #[test]
    fn window_and_borderless_do_not_resize_a_windowed_swap_chain() {
        for mode in [DisplayMode::Windowed, DisplayMode::Borderless] {
            let mut b = Fake::default();
            transition(&mut b, false, mode, true).unwrap();
            assert_eq!(b.calls, ["query"]);
        }
    }

    #[test]
    fn loses_and_regains_exclusive_only_with_focus() {
        let mut b = Fake {
            actual: true,
            ..Fake::default()
        };
        assert!(
            !transition(&mut b, true, DisplayMode::Exclusive, false)
                .unwrap()
                .exclusive
        );
        assert_eq!(b.calls, ["query", "drain-and-resize", "leave", "query"]);
        b.calls.clear();
        assert!(
            transition(&mut b, false, DisplayMode::Exclusive, true)
                .unwrap()
                .exclusive
        );
        assert_eq!(b.calls, ["query", "drain-and-resize", "enter", "query"]);
    }

    #[test]
    fn automatic_dxgi_exit_still_requires_a_resize() {
        let mut b = Fake::default();
        transition(&mut b, true, DisplayMode::Exclusive, false).unwrap();
        assert_eq!(b.calls, ["query", "drain-and-resize"]);
    }

    #[test]
    fn rejected_entry_falls_back_without_retrying_or_disabling_frame_generation() {
        let mut b = Fake {
            reject: true,
            ..Fake::default()
        };
        let t = transition(&mut b, false, DisplayMode::Exclusive, true).unwrap();
        assert!(!t.exclusive && t.fallback);
        assert_eq!(b.calls, ["query", "drain-and-resize", "enter", "query"]);
        b.calls.clear();
        transition(&mut b, false, DisplayMode::Borderless, true).unwrap();
        assert_eq!(b.calls, ["query"]);
    }

    #[test]
    fn request_revision_bumps_do_not_change_the_mode_nibble() {
        let borderless = DisplayMode::next_request(0, DisplayMode::Borderless);
        let bumped = borderless.wrapping_add(4); // focus/exclusive counter style
        assert_eq!(
            DisplayMode::from_request(borderless),
            DisplayMode::Borderless
        );
        assert_eq!(DisplayMode::from_request(bumped), DisplayMode::Borderless);
        let windowed = DisplayMode::next_request(borderless, DisplayMode::Windowed);
        assert_eq!(DisplayMode::from_request(windowed), DisplayMode::Windowed);
        assert_ne!(windowed >> 32, borderless >> 32);
    }

    #[test]
    fn alt_enter_remembers_the_selected_fullscreen_kind() {
        assert_eq!(
            DisplayMode::Exclusive.toggled(DisplayMode::Exclusive),
            DisplayMode::Windowed
        );
        assert_eq!(
            DisplayMode::Windowed.toggled(DisplayMode::Exclusive),
            DisplayMode::Exclusive
        );
        assert_eq!(
            DisplayMode::Windowed.toggled(DisplayMode::Borderless),
            DisplayMode::Borderless
        );
    }

    #[test]
    fn request_versions_distinguish_repeated_requests_and_focus_events() {
        let first = DisplayMode::next_request(0, DisplayMode::Exclusive);
        let again = DisplayMode::next_request(first, DisplayMode::Exclusive);
        assert_ne!(first, again);
        assert_eq!(DisplayMode::from_request(first), DisplayMode::Exclusive);
        assert_eq!(DisplayMode::from_request(again), DisplayMode::Exclusive);
    }

    #[test]
    fn fallback_survives_dxgi_focus_messages_but_never_overwrites_a_new_selection() {
        let request = DisplayMode::next_request(0, DisplayMode::Exclusive);
        let focus = request + 4;
        assert_eq!(
            DisplayMode::fallback_request(request, focus),
            Some((focus & !3) | 1)
        );
        let newer = DisplayMode::next_request(focus, DisplayMode::Windowed);
        assert_eq!(DisplayMode::fallback_request(request, newer), None);
    }
}
