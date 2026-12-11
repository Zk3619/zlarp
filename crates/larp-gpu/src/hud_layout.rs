//! Experimental minimap placement and scale, applied before HUD composition.
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering};

static EDGES: AtomicBool = AtomicBool::new(false);
static SCALE: AtomicU32 = AtomicU32::new(1.0f32.to_bits());
static LIVE: AtomicBool = AtomicBool::new(false);
static ACTIVE_STAGE: AtomicU64 = AtomicU64::new(0);

pub fn enable_live(stage: (u32, u32)) {
    set_active_virtual_size(stage);
    LIVE.store(true, Ordering::Release);
}

pub fn live() -> bool {
    LIVE.load(Ordering::Acquire)
}

pub fn set_active_virtual_size(stage: (u32, u32)) {
    ACTIVE_STAGE.store(
        u64::from(stage.0) | u64::from(stage.1) << 32,
        Ordering::Release,
    );
}

pub fn active_virtual_size() -> Option<(u32, u32)> {
    let value = ACTIVE_STAGE.load(Ordering::Acquire);
    (value != 0).then_some((value as u32, (value >> 32) as u32))
}

pub fn ask_placement(value: f64) {
    EDGES.store(value == 1.0, Ordering::Relaxed);
}

pub fn ask_scale(value: f64) {
    let value = if value.is_finite() {
        value.clamp(0.5, 1.5) as f32
    } else {
        1.0
    };
    SCALE.store(value.to_bits(), Ordering::Relaxed);
}

/// `LARP_EXPERIMENTAL_VIRTUAL_HUD=1`: the experimental virtual HUD, read
/// once for the run. Every reader of the switch asks here, so all agree.
pub fn virtual_hud() -> bool {
    static VIRTUAL: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *VIRTUAL.get_or_init(|| {
        let value = std::env::var("LARP_EXPERIMENTAL_VIRTUAL_HUD").ok();
        virtual_hud_said(value.as_deref())
    })
}

fn virtual_hud_said(value: Option<&str>) -> bool {
    value.is_some_and(|v| v.trim() == "1")
}

pub(crate) fn active() -> bool {
    !virtual_hud()
        && larp_core::NATIVE_OUTPUT.get().is_some()
        && (EDGES.load(Ordering::Relaxed) || f32::from_bits(SCALE.load(Ordering::Relaxed)) != 1.0)
}

/// Virtual dimensions used for layout. A larger virtual surface makes the
/// authored UI proportionally smaller when the title maps it to the output.
/// The centered mode uses the 16:9 authored stage, while the edge mode
/// spans the actual output aspect ratio.
pub(crate) fn virtual_size(output: (u32, u32), edges: bool, scale: f32) -> Option<(u32, u32)> {
    let (width, height) = output;
    if width == 0 || height == 0 || !scale.is_finite() || !(0.5..=1.5).contains(&scale) {
        return None;
    }
    let base_height = 2160.0_f64 / f64::from(scale);
    let base_width = if edges {
        base_height * f64::from(width) / f64::from(height)
    } else {
        base_height * 16.0 / 9.0
    };
    if base_width > 16384.0 || base_height > 16384.0 {
        return None;
    }
    Some((base_width.round() as u32, base_height.round() as u32))
}

/// Whether the screen-edge layout was selected for this run.
pub fn selected_edges() -> bool {
    EDGES.load(Ordering::Relaxed)
}

/// Read the choices fixed for this run before title initialization.
pub fn selected_virtual_size(output: (u32, u32)) -> Option<(u32, u32)> {
    virtual_size(
        output,
        EDGES.load(Ordering::Relaxed),
        f32::from_bits(SCALE.load(Ordering::Relaxed)),
    )
}

struct RadarFix {
    /// Outer widget, fractions of the UI surface that is stretched over the window.
    panel: Option<(f32, f32, f32, f32)>,
    /// Map image inside that widget, same fractions. Blips use this, not the chrome.
    map: Option<(f32, f32, f32, f32)>,
    seen: Option<std::time::Instant>,
}

static RADAR: std::sync::Mutex<RadarFix> = std::sync::Mutex::new(RadarFix {
    panel: None,
    map: None,
    seen: None,
});

/// `true` while the radar quad is still being drawn. The stored rectangle is
/// kept after the panel leaves, so chat can sit in that corner.
pub fn radar_present() -> bool {
    let seen = RADAR.lock().unwrap_or_else(|e| e.into_inner()).seen;
    seen.is_some_and(|at| at.elapsed() < std::time::Duration::from_millis(500))
}

/// `kind` 2 is the map image; anything else is the outer panel.
pub(crate) fn note_radar_norm(kind: u8, left: f32, top: f32, right: f32, bottom: f32) {
    if !(right > left && bottom > top && [left, top, right, bottom].iter().all(|n| n.is_finite())) {
        return;
    }
    if left < -0.02 || top < -0.02 || right > 1.05 || bottom > 1.05 {
        return;
    }
    let mut radar = RADAR.lock().unwrap_or_else(|e| e.into_inner());
    let slot = if kind == 2 {
        &mut radar.map
    } else {
        &mut radar.panel
    };
    *slot = Some((left, top, right, bottom));
    radar.seen = Some(std::time::Instant::now());
}

/// The outer radar panel in `frame` pixels. The UI surface is stretched over
/// the window the same way the present stretches that plane, including the
/// 16:9 fit when the output is wider or taller than the interface.
pub fn radar_in_frame(frame_w: u32, frame_h: u32) -> Option<(f32, f32, f32, f32)> {
    let norm = {
        let radar = RADAR.lock().unwrap_or_else(|e| e.into_inner());
        wider(radar.panel, radar.map)?
    };
    Some(map_ui_norm(norm, frame_w, frame_h))
}

/// The map image in `frame` pixels. The narrower of the two quads is the map;
/// blips use that so the widget's chrome is not treated as world distance.
pub fn radar_map_in_frame(frame_w: u32, frame_h: u32) -> Option<(f32, f32, f32, f32)> {
    let norm = {
        let radar = RADAR.lock().unwrap_or_else(|e| e.into_inner());
        narrower(radar.panel, radar.map)?
    };
    Some(map_ui_norm(norm, frame_w, frame_h))
}

fn wider(
    panel: Option<(f32, f32, f32, f32)>,
    map: Option<(f32, f32, f32, f32)>,
) -> Option<(f32, f32, f32, f32)> {
    match (panel, map) {
        (Some(panel), Some(map)) => Some(if span(panel) >= span(map) { panel } else { map }),
        (Some(panel), None) => Some(panel),
        (None, Some(map)) => Some(map),
        (None, None) => None,
    }
}

fn narrower(
    panel: Option<(f32, f32, f32, f32)>,
    map: Option<(f32, f32, f32, f32)>,
) -> Option<(f32, f32, f32, f32)> {
    match (panel, map) {
        (Some(panel), Some(map)) => Some(if span(panel) <= span(map) { panel } else { map }),
        (Some(panel), None) => Some(panel),
        (None, Some(map)) => Some(map),
        (None, None) => None,
    }
}

fn span(rect: (f32, f32, f32, f32)) -> f32 {
    (rect.2 - rect.0) * (rect.3 - rect.1)
}

/// Where a UI-surface fraction lands once that surface is stretched onto `frame`.
pub fn map_ui_norm(norm: (f32, f32, f32, f32), frame_w: u32, frame_h: u32) -> (f32, f32, f32, f32) {
    let (ox, oy, rw, rh) = ui_viewport(frame_w, frame_h);
    (
        ox + norm.0 * rw,
        oy + norm.1 * rh,
        ox + norm.2 * rw,
        oy + norm.3 * rh,
    )
}

fn ui_viewport(frame_w: u32, frame_h: u32) -> (f32, f32, f32, f32) {
    let (w, h) = (frame_w as f32, frame_h as f32);
    if w < 1.0 || h < 1.0 {
        return (0.0, 0.0, w, h);
    }
    // Same fit `planes` uses when the interface plane is blended onto an
    // output of its own size: a 16:9 UI inside a wider or taller window.
    let letterbox = !active() && larp_core::NATIVE_OUTPUT.get() == Some((frame_w, frame_h));
    if !letterbox {
        return (0.0, 0.0, w, h);
    }
    fit_16_9(w, h)
}

fn fit_16_9(w: f32, h: f32) -> (f32, f32, f32, f32) {
    let ratio = (h * 16.0 / 9.0) / w;
    let width = w * ratio.min(1.0);
    let height = h * ratio.recip().min(1.0);
    ((w - width) * 0.5, (h - height) * 0.5, width, height)
}

/// Rectangle of a quad in a render target of `target` pixels.
/// Vertices may be target pixels, 0..1 texture space, or clip space
/// (clip +y is the top of the picture, as the frontend projection uses).
/// Only a panel in the lower left is kept: that is where this build draws the radar.
pub(crate) fn quad_rect(verts: &[(f32, f32)], target: (f32, f32)) -> Option<(f32, f32, f32, f32)> {
    if verts.len() < 3 {
        return None;
    }
    let (tw, th) = target;
    if tw < 1.0 || th < 1.0 {
        return None;
    }
    let (mut minx, mut maxx, mut miny, mut maxy) = (f32::MAX, f32::MIN, f32::MAX, f32::MIN);
    for &(x, y) in verts {
        if !x.is_finite() || !y.is_finite() {
            return None;
        }
        minx = minx.min(x);
        maxx = maxx.max(x);
        miny = miny.min(y);
        maxy = maxy.max(y);
    }
    let span_x = maxx - minx;
    let rect = if maxx <= tw * 1.02
        && maxy <= th * 1.02
        && minx >= -2.0
        && miny >= -2.0
        && span_x > 16.0
    {
        (minx, miny, maxx, maxy)
    } else if minx >= -0.02 && miny >= -0.02 && maxx <= 1.02 && maxy <= 1.02 && span_x > 0.02 {
        (minx * tw, miny * th, maxx * tw, maxy * th)
    } else if (-1.05..=1.05).contains(&minx)
        && (-1.05..=1.05).contains(&maxx)
        && (-1.05..=1.05).contains(&miny)
        && (-1.05..=1.05).contains(&maxy)
        && (0.02..2.05).contains(&span_x)
    {
        (
            (minx + 1.0) * 0.5 * tw,
            (1.0 - maxy) * 0.5 * th,
            (maxx + 1.0) * 0.5 * tw,
            (1.0 - miny) * 0.5 * th,
        )
    } else {
        return None;
    };
    plausible_radar(rect, tw, th).then_some(rect)
}

/// `clip = vertex * scale + translation`, then [`quad_rect`].
pub(crate) fn transformed_quad(
    verts: &[(f32, f32)],
    scale: (f32, f32),
    trans: (f32, f32),
    target: (f32, f32),
) -> Option<(f32, f32, f32, f32)> {
    let moved: Vec<(f32, f32)> = verts
        .iter()
        .map(|&(x, y)| (x * scale.0 + trans.0, y * scale.1 + trans.1))
        .collect();
    quad_rect(&moved, target)
}

fn plausible_radar(rect: (f32, f32, f32, f32), tw: f32, th: f32) -> bool {
    let (left, top, right, bottom) = rect;
    let (w, h) = (right - left, bottom - top);
    if w < tw * 0.08 || h < th * 0.05 || w > tw * 0.5 || h > th * 0.45 {
        return false;
    }
    let (cx, cy) = ((left + right) * 0.5, (top + bottom) * 0.5);
    cx < tw * 0.45 && cy > th * 0.5
}

pub(crate) fn viewport(
    original: windows::Win32::Graphics::Direct3D12::D3D12_VIEWPORT,
    minimap: bool,
) -> Option<windows::Win32::Graphics::Direct3D12::D3D12_VIEWPORT> {
    if !active() {
        return None;
    }
    let (width, height) = larp_core::NATIVE_OUTPUT.get()?;
    let (stage_width, stage_height) = virtual_size((width, height), false, 1.0)?;
    let ratio = (height as f32 * stage_width as f32) / (width as f32 * stage_height as f32);
    let scale = if minimap {
        f32::from_bits(SCALE.load(Ordering::Relaxed))
    } else {
        1.0
    };
    let edges = minimap && EDGES.load(Ordering::Relaxed);
    virtual_size((width, height), edges, scale)?;
    let horizontal = ratio.min(1.0);
    let vertical = ratio.recip().min(1.0);
    let left = if edges {
        0.0
    } else {
        1920.0 * (1.0 - horizontal)
    };
    Some(windows::Win32::Graphics::Direct3D12::D3D12_VIEWPORT {
        TopLeftX: left,
        TopLeftY: 1080.0 * (1.0 - vertical) + 2160.0 * vertical * (1.0 - scale),
        Width: 3840.0 * horizontal * scale,
        Height: 2160.0 * vertical * scale,
        ..original
    })
}

#[cfg(test)]
mod tests {
    use super::{virtual_hud_said, virtual_size};

    /// cmd keeps the space in `set LARP_EXPERIMENTAL_VIRTUAL_HUD=1 && larp ...`.
    #[test]
    fn the_virtual_hud_switch_ignores_surrounding_whitespace() {
        for on in ["1", "1 ", " 1", "1\r\n"] {
            assert!(virtual_hud_said(Some(on)), "{on:?} turns it on");
        }
        for off in ["0", "", " ", "10", "on"] {
            assert!(!virtual_hud_said(Some(off)), "{off:?} leaves it off");
        }
        assert!(!virtual_hud_said(None));
    }

    #[test]
    fn virtual_dimensions_preserve_layout_across_aspects_and_scales() {
        assert_eq!(virtual_size((3440, 1440), false, 1.0), Some((3840, 2160)));
        assert_eq!(virtual_size((3440, 1440), true, 1.0), Some((5160, 2160)));
        assert_eq!(virtual_size((3440, 1440), true, 0.75), Some((6880, 2880)));
        assert_eq!(virtual_size((5120, 1440), true, 1.0), Some((7680, 2160)));
        assert_eq!(virtual_size((2560, 1440), true, 1.0), Some((3840, 2160)));
        assert_eq!(virtual_size((0, 1440), true, 1.0), None);
        assert_eq!(virtual_size((3440, 1440), true, f32::NAN), None);
        assert_eq!(virtual_size((16384, 360), true, 0.5), None);
    }

    #[test]
    fn a_pixel_quad_in_the_lower_left_is_the_radar_panel() {
        let rect = super::quad_rect(
            &[
                (80.0, 1500.0),
                (1080.0, 1500.0),
                (1080.0, 2100.0),
                (80.0, 2100.0),
            ],
            (3840.0, 2160.0),
        );
        assert_eq!(rect, Some((80.0, 1500.0, 1080.0, 2100.0)));
    }

    #[test]
    fn a_fullscreen_quad_is_not_the_radar() {
        assert!(
            super::quad_rect(
                &[(0.0, 0.0), (3840.0, 0.0), (3840.0, 2160.0)],
                (3840.0, 2160.0)
            )
            .is_none()
        );
    }

    #[test]
    fn a_ui_fraction_maps_onto_the_frame() {
        let full = super::map_ui_norm((0.10, 0.70, 0.30, 0.95), 1920, 1080);
        assert!((full.0 - 192.0).abs() < 0.5, "{full:?}");
        assert!((full.1 - 756.0).abs() < 0.5, "{full:?}");
        assert!((full.2 - 576.0).abs() < 0.5, "{full:?}");
        assert!((full.3 - 1026.0).abs() < 0.5, "{full:?}");
    }

    #[test]
    fn a_wide_frame_keeps_the_16_9_interface_between_the_side_bars() {
        let (x, y, w, h) = super::fit_16_9(2560.0, 1080.0);
        assert!((x - 320.0).abs() < 0.5, "{x}");
        assert!(y.abs() < 0.5, "{y}");
        assert!((w - 1920.0).abs() < 0.5, "{w}");
        assert!((h - 1080.0).abs() < 0.5, "{h}");
    }

    #[test]
    fn a_clip_space_quad_lands_on_the_lower_left() {
        // Clip +y is the top. A quad on the left, low on the picture.
        let rect = super::quad_rect(
            &[
                (-0.95, -0.55),
                (-0.45, -0.55),
                (-0.45, -0.95),
                (-0.95, -0.95),
            ],
            (3840.0, 2160.0),
        )
        .expect("panel");
        assert!(rect.0 < 200.0, "{rect:?}");
        assert!(rect.1 > 1080.0, "{rect:?}");
    }
}
