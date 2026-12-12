//! The output mode and the sizes of the display planes composited into it
//! are independent. In particular a 1080p scene can carry a 4K UI plane.
use std::sync::OnceLock;
use std::sync::atomic::{AtomicU64, Ordering};

type Size = (u32, u32);
// Publish both dimensions together: presentation must never see half a resize.
#[derive(Default)]
struct SelectedSize(AtomicU64);

impl SelectedSize {
    fn set(&self, width: u32, height: u32) {
        if width != 0 && height != 0 {
            self.0.store(
                u64::from(width) | (u64::from(height) << 32),
                Ordering::Release,
            );
        }
    }

    fn get(&self) -> Option<Size> {
        match self.0.load(Ordering::Acquire) {
            0 => None,
            pair => Some((pair as u32, (pair >> 32) as u32)),
        }
    }
}

static SELECTED: SelectedSize = SelectedSize(AtomicU64::new(0));
static MAX_IMPLICIT: OnceLock<Size> = OnceLock::new();

/// Publish at startup or at a renderer reset after committing the output size.
pub fn set_present_size(width: u32, height: u32) {
    SELECTED.set(width, height);
}

/// Caps implicit swapchain sizing (used when no explicit resolution was requested)
/// so a high-res UI overlay plane does not inflate a default Series S swapchain to 4K.
pub fn set_default_present_cap(width: u32, height: u32) {
    if width != 0 && height != 0 {
        let _ = MAX_IMPLICIT.set((width, height));
    }
}

pub(crate) fn for_planes(scene: Size, overlays: impl Iterator<Item = Size>) -> Size {
    resolve(SELECTED.get(), MAX_IMPLICIT.get().copied(), scene, overlays)
}

fn resolve(
    selected: Option<Size>,
    cap: Option<Size>,
    scene: Size,
    overlays: impl Iterator<Item = Size>,
) -> Size {
    selected.unwrap_or_else(|| {
        let (w, h) = overlays.fold(scene, |(w, h), (x, y)| (w.max(x), h.max(y)));
        match cap {
            Some((cw, ch)) => (w.min(cw), h.min(ch)),
            None => (w, h),
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn output_can_change_repeatedly_and_invalid_sizes_preserve_the_last_pair() {
        let selected = SelectedSize::default();
        assert_eq!(selected.get(), None);
        for output in [(3840, 2160), (1280, 720), (2560, 1440), (3840, 2160)] {
            selected.set(output.0, output.1);
            assert_eq!(selected.get(), Some(output));
            selected.set(0, output.1);
            selected.set(output.0, 0);
            assert_eq!(selected.get(), Some(output));
            assert_eq!(
                resolve(
                    selected.get(),
                    Some((1920, 1080)),
                    (1920, 1080),
                    [].into_iter()
                ),
                output
            );
        }
    }

    #[test]
    fn menus_gameplay_and_hud_toggles_do_not_resize_an_explicit_output() {
        let hd = (1920, 1080);
        let uhd = (3840, 2160);
        for output in [hd, (2560, 1440), (3840, 1200), uhd] {
            for (scene, planes) in [
                (uhd, &[][..]),
                (hd, &[uhd][..]),
                (hd, &[][..]),
                (output, &[uhd][..]),
            ] {
                assert_eq!(
                    resolve(Some(output), None, scene, planes.iter().copied()),
                    output
                );
            }
        }
    }

    #[test]
    fn without_a_mode_the_title_still_sizes_the_display_with_all_its_planes() {
        assert_eq!(
            resolve(None, None, (1280, 720), [].into_iter()),
            (1280, 720)
        );
        assert_eq!(
            resolve(None, None, (1920, 1080), [(3840, 2160)].into_iter()),
            (3840, 2160)
        );
        assert_eq!(
            resolve(None, None, (1920, 1200), [(2560, 1080)].into_iter()),
            (2560, 1200)
        );
    }

    #[test]
    fn series_s_default_cap_prevents_4k_ui_overlay_from_inflating_swapchain_but_preserves_explicit_mode()
     {
        let cap = Some((1920, 1080));
        assert_eq!(
            resolve(None, cap, (1920, 1080), [(3840, 2160)].into_iter()),
            (1920, 1080)
        );
        assert_eq!(resolve(None, cap, (1280, 720), [].into_iter()), (1280, 720));
        assert_eq!(
            resolve(
                Some((2560, 1440)),
                cap,
                (2560, 1440),
                [(3840, 2160)].into_iter()
            ),
            (2560, 1440)
        );
    }
}
