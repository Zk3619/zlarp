//! Screen marks for other SixM players: a name above the camera, a chat
//! panel, and arrows on the minimap and the open world map.
//!
//! The camera matrix rows are right, up, back and position. Heading 0 looks
//! along +Y. A name uses the same colour as that player's map arrow and chat.

use larp_hle::mapmouse::{MapPlane, world_to_map_norm};

pub const NAME_RANGE: f32 = 80.0;
pub const MINIMAP_RANGE: f32 = 120.0;
pub const CHAT_WINDOW: usize = 5;

const PALETTE: [[u8; 3]; 8] = [
    [255, 99, 99],
    [96, 196, 255],
    [255, 206, 84],
    [120, 220, 140],
    [214, 140, 255],
    [255, 154, 72],
    [120, 240, 220],
    [255, 120, 176],
];

pub fn player_color(id: u16) -> [u8; 3] {
    PALETTE[(id as usize) % PALETTE.len()]
}

#[derive(Clone, Copy, Debug)]
pub struct Cam {
    pub matrix: [[f32; 4]; 4],
    pub fov_degrees: f32,
    pub aspect: f32,
}

/// Where `world` lands on a `width` x `height` picture. `None` when it is
/// behind the camera or off the sides.
pub fn project(cam: &Cam, world: [f32; 3], width: u32, height: u32) -> Option<(f32, f32)> {
    if width == 0 || height == 0 {
        return None;
    }
    let right = cam.matrix[0];
    let up = cam.matrix[1];
    let back = cam.matrix[2];
    let eye = cam.matrix[3];
    let d = [world[0] - eye[0], world[1] - eye[1], world[2] - eye[2]];
    if !d.iter().all(|n| n.is_finite()) {
        return None;
    }
    let dot = |axis: [f32; 4]| d[0] * axis[0] + d[1] * axis[1] + d[2] * axis[2];
    let cx = dot(right);
    let cy = dot(up);
    let depth = -dot(back);
    if depth < 0.4 {
        return None;
    }
    let fov = if cam.fov_degrees.is_finite() && (20.0..140.0).contains(&cam.fov_degrees) {
        cam.fov_degrees.to_radians()
    } else {
        55.0_f32.to_radians()
    };
    let aspect = if cam.aspect.is_finite() && (0.5..4.0).contains(&cam.aspect) {
        cam.aspect
    } else {
        width as f32 / height as f32
    };
    let ndc_x = (cx / depth) / (aspect * (fov * 0.5).tan());
    let ndc_y = (cy / depth) / (fov * 0.5).tan();
    if !ndc_x.is_finite() || !ndc_y.is_finite() || ndc_x.abs() > 1.2 || ndc_y.abs() > 1.2 {
        return None;
    }
    Some((
        (ndc_x * 0.5 + 0.5) * width as f32,
        (0.5 - ndc_y * 0.5) * height as f32,
    ))
}

#[derive(Clone, Copy)]
pub struct Radar {
    pub left: f32,
    pub top: f32,
    pub right: f32,
    pub bottom: f32,
}

fn radar_from_frame(rect: Option<(f32, f32, f32, f32)>, width: u32, height: u32) -> Option<Radar> {
    let (left, top, right, bottom) = rect?;
    (left >= -1.0
        && top >= -1.0
        && right <= width as f32 * 1.05
        && bottom <= height as f32 * 1.05
        && right > left
        && bottom > top)
        .then_some(Radar {
            left,
            top,
            right,
            bottom,
        })
}

/// The minimap panel in this frame. The radar quad is stored as a fraction of
/// the UI surface and mapped with the same stretch that surface gets on the
/// window. Before that draw has been seen, a lower-left stand-in keeps tests working.
pub fn minimap_layout(width: u32, height: u32) -> Radar {
    if let Some(radar) = radar_from_frame(
        larp_gpu::hud_layout::radar_in_frame(width, height),
        width,
        height,
    ) {
        return radar;
    }
    let h = height as f32;
    let cx = width as f32 * 0.105;
    let cy = h * 0.845;
    let radius = h * 0.072;
    Radar {
        left: cx - radius,
        top: cy - radius,
        right: cx + radius,
        bottom: cy + radius,
    }
}

/// The map image inside the radar, for player marks. The outer panel is the fallback.
pub fn minimap_map(width: u32, height: u32) -> Radar {
    radar_from_frame(
        larp_gpu::hud_layout::radar_map_in_frame(width, height),
        width,
        height,
    )
    .unwrap_or_else(|| minimap_layout(width, height))
}

/// Heading-up point inside the minimap panel. `heading` is the local camera's.
/// The camera itself is the centre of the panel; the title draws that player.
pub fn minimap_point(
    radar: Radar,
    dx: f32,
    dy: f32,
    heading_deg: f32,
    range: f32,
) -> Option<(f32, f32)> {
    if range <= 1.0 || !heading_deg.is_finite() {
        return None;
    }
    let half_w = (radar.right - radar.left) * 0.5;
    let half_h = (radar.bottom - radar.top) * 0.5;
    if half_w < 1.0 || half_h < 1.0 {
        return None;
    }
    let (s, c) = (-heading_deg).to_radians().sin_cos();
    let rx = dx * c - dy * s;
    let ry = dx * s + dy * c;
    let nx = rx / range;
    let ny = -ry / range;
    if nx.abs() > 1.0 || ny.abs() > 1.0 {
        return None;
    }
    let cx = (radar.left + radar.right) * 0.5;
    let cy = (radar.top + radar.bottom) * 0.5;
    Some((cx + nx * half_w, cy + ny * half_h))
}

/// Arrow direction in radians, 0 pointing up the screen.
pub fn arrow_angle(theirs: f32, mine: f32) -> f32 {
    (theirs - mine).to_radians()
}

/// The 16:9 picture inside `width` x `height`, so a map norm lands on the map.
pub fn map_pixel(nx: f32, ny: f32, width: u32, height: u32) -> Option<(f32, f32)> {
    if !(0.0..=1.0).contains(&nx) || !(0.0..=1.0).contains(&ny) {
        return None;
    }
    let (ow, oh) = (width as f32, height as f32);
    let content_w = ow.min(oh * 16.0 / 9.0);
    let content_h = oh.min(ow * 9.0 / 16.0);
    Some((
        (ow - content_w) * 0.5 + nx * content_w,
        (oh - content_h) * 0.5 + ny * content_h,
    ))
}

/// Screen angle of a heading on the open map. 0 points up the picture.
pub fn map_facing(plane: MapPlane, x: f32, y: f32, heading: f32) -> Option<f32> {
    if !heading.is_finite() {
        return None;
    }
    let step = heading.to_radians();
    let (nx0, ny0) = world_to_map_norm(x, y, plane)?;
    let (nx1, ny1) = world_to_map_norm(x + step.sin(), y + step.cos(), plane)?;
    let (dx, dy) = (nx1 - nx0, ny1 - ny0);
    (dx.is_finite() && dy.is_finite() && dx * dx + dy * dy > 1.0e-12).then_some(dx.atan2(-dy))
}

pub fn map_arrow(plane: MapPlane, x: f32, y: f32, width: u32, height: u32) -> Option<(f32, f32)> {
    let (nx, ny) = world_to_map_norm(x, y, plane)?;
    if !(0.02..=0.98).contains(&nx) || !(0.08..=0.98).contains(&ny) {
        return None;
    }
    map_pixel(nx, ny, width, height)
}

/// `scroll` 0 is the newest lines. The range is oldest-first within the window.
pub fn chat_window(len: usize, scroll: usize) -> std::ops::Range<usize> {
    if len == 0 {
        return 0..0;
    }
    let window = CHAT_WINDOW.min(len);
    let scroll = scroll.min(len - window);
    let end = len - scroll;
    (end - window)..end
}

#[derive(Clone, Debug)]
pub struct Person {
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub heading: f32,
    pub name: String,
    pub color: [u8; 3],
    /// A name above the camera. The local player is an arrow only.
    pub named: bool,
}

#[derive(Clone, Debug)]
pub struct ChatLine {
    pub time: String,
    pub name: String,
    pub text: String,
    pub color: [u8; 3],
}

#[derive(Clone, Debug)]
pub struct Scene {
    pub camera: Option<Cam>,
    pub local_heading: f32,
    pub people: Vec<Person>,
    pub chat: Vec<ChatLine>,
    /// Honoured while `draft` is set. 0 is the newest lines.
    pub scroll: usize,
    pub draft: Option<String>,
    pub map: Option<MapPlane>,
    /// The game is drawing the radar this frame. When it is not, chat uses
    /// the radar's own corner instead of floating above an empty slot.
    pub radar_present: bool,
}

pub fn paint(scene: &Scene, width: u32, height: u32) -> Vec<[u8; 4]> {
    let mut pixels = vec![[0u8; 4]; (width as usize).saturating_mul(height as usize)];
    if width == 0 || height == 0 {
        return pixels;
    }
    if let Some(cam) = scene.camera {
        for person in &scene.people {
            let dist = ((person.x - cam.matrix[3][0]).powi(2)
                + (person.y - cam.matrix[3][1]).powi(2)
                + (person.z - cam.matrix[3][2]).powi(2))
            .sqrt();
            if person.named && dist <= NAME_RANGE {
                stamp_figure(&mut pixels, width, height, &cam, person);
                if let Some((x, y)) =
                    project(&cam, [person.x, person.y, person.z + 0.45], width, height)
                {
                    let px = (height as f32 / 941.0 * 18.0).clamp(14.0, 28.0);
                    let (tw, th, mask) = larp_gpu::overlay::line_coverage(person.name.as_str(), px);
                    blit_mask(
                        &mut pixels,
                        width,
                        height,
                        x as i32 - tw as i32 / 2,
                        y as i32 - th as i32 - 4,
                        tw,
                        th,
                        &mask,
                        person.color,
                        width as i32,
                    );
                }
            }
        }
    }
    let radar = minimap_map(width, height);
    for person in &scene.people {
        if !person.named {
            continue;
        }
        if let Some(plane) = scene.map {
            if let Some((x, y)) = map_arrow(plane, person.x, person.y, width, height) {
                let angle = map_facing(plane, person.x, person.y, person.heading).unwrap_or(0.0);
                stamp_blip(&mut pixels, width, height, x, y, angle, person.color);
            }
        } else if scene.radar_present {
            let Some(cam) = scene.camera else { continue };
            let (dx, dy) = (person.x - cam.matrix[3][0], person.y - cam.matrix[3][1]);
            if let Some((x, y)) = minimap_point(radar, dx, dy, scene.local_heading, MINIMAP_RANGE) {
                stamp_blip(
                    &mut pixels,
                    width,
                    height,
                    x,
                    y,
                    arrow_angle(person.heading, scene.local_heading),
                    person.color,
                );
            }
        }
    }
    paint_chat(&mut pixels, width, height, scene);
    pixels
}

/// Where the chat sits. With the radar on screen, the left edge matches the
/// panel and lines grow upward from a gap above it, stopping at mid-screen.
/// With no radar, the lowest line sits on the panel's bottom, in that corner.
pub fn chat_anchor(width: u32, height: u32, radar_present: bool) -> (f32, f32, f32) {
    let radar = minimap_layout(width, height);
    let gap = (height as f32 * 0.022).max(14.0);
    let floor = height as f32 - 8.0;
    let bottom = if radar_present {
        radar.top - gap
    } else {
        radar.bottom.min(floor)
    };
    let ceiling = height as f32 * 0.5;
    let x = radar.left.max(12.0);
    (x, bottom, ceiling)
}

fn paint_chat(pixels: &mut [[u8; 4]], width: u32, height: u32, scene: &Scene) {
    let scroll = if scene.draft.is_some() {
        scene.scroll
    } else {
        0
    };
    let shown = chat_window(scene.chat.len(), scroll);
    let rows: Vec<(String, [u8; 3], String)> = scene
        .chat
        .get(shown)
        .into_iter()
        .flatten()
        .map(|line| {
            (
                format!("{} {}:", line.time, line.name),
                line.color,
                line.text.clone(),
            )
        })
        .collect();
    if rows.is_empty() && scene.draft.is_none() {
        return;
    }
    let px = (height as f32 / 941.0 * 17.0).clamp(14.0, 28.0);
    let (x0, bottom, ceiling) = chat_anchor(width, height, scene.radar_present);
    // One stride for every row, so a new line scrolls by exactly that much
    // and the input row never changes how tall a history line is.
    let stride = (px * 1.35).round().max(px + 4.0);
    let limit = (width as f32 * 0.42) as i32;
    let input = scene.draft.is_some();
    let history_bottom = if input { bottom - stride } else { bottom };
    let mut y = history_bottom;
    for (prefix, color, text) in rows.into_iter().rev() {
        let top = y - stride;
        if top < ceiling {
            break;
        }
        blit_line(
            pixels, width, height, x0, top, px, &prefix, color, &text, limit,
        );
        y = top;
    }
    if let Some(draft) = &scene.draft {
        let top = bottom - stride;
        let body = format!("> {draft}_");
        blit_line(
            pixels,
            width,
            height,
            x0,
            top,
            px,
            "",
            [255, 255, 255],
            &body,
            limit,
        );
        let (tw, _, _) = larp_gpu::overlay::line_coverage(&body, px);
        larp_hle::modules::lifecycle::set_text_caret(
            x0.round() as i32 + tw as i32,
            top.round() as i32,
            width,
            height,
        );
    }
}

fn blit_line(
    pixels: &mut [[u8; 4]],
    width: u32,
    height: u32,
    x0: f32,
    top: f32,
    px: f32,
    prefix: &str,
    color: [u8; 3],
    text: &str,
    limit: i32,
) {
    let py = top.round() as i32;
    let (pw, ph, pmask) = if prefix.is_empty() {
        (0, 0, Vec::new())
    } else {
        larp_gpu::overlay::line_coverage(prefix, px)
    };
    let (tw, th, tmask) = if text.is_empty() {
        (0, 0, Vec::new())
    } else {
        larp_gpu::overlay::line_coverage(text, px)
    };
    let ink = ink_left(&pmask, pw, ph);
    blit_mask(
        pixels,
        width,
        height,
        x0.round() as i32 - ink as i32,
        py,
        pw,
        ph,
        &pmask,
        color,
        limit,
    );
    let gap = if prefix.is_empty() {
        0
    } else {
        (px * 0.35).round() as i32
    };
    let body = if prefix.is_empty() {
        color
    } else {
        [236, 236, 232]
    };
    let text_ink = if prefix.is_empty() {
        ink_left(&tmask, tw, th)
    } else {
        0
    };
    blit_mask(
        pixels,
        width,
        height,
        x0.round() as i32 - ink as i32 + pw as i32 + gap - text_ink as i32,
        py,
        tw,
        th,
        &tmask,
        body,
        limit,
    );
}

/// First column that has ink, so a glyph's side bearing does not shift the line.
fn ink_left(mask: &[u8], w: u32, h: u32) -> u32 {
    if w == 0 || h == 0 || mask.len() < (w * h) as usize {
        return 0;
    }
    for col in 0..w {
        for row in 0..h {
            if mask[(row * w + col) as usize] > 0 {
                return col;
            }
        }
    }
    0
}

fn blit_mask(
    pixels: &mut [[u8; 4]],
    width: u32,
    height: u32,
    x: i32,
    y: i32,
    gw: u32,
    gh: u32,
    mask: &[u8],
    color: [u8; 3],
    limit: i32,
) {
    if gw == 0 || gh == 0 || mask.len() < (gw * gh) as usize {
        return;
    }
    for row in 0..gh {
        for col in 0..gw {
            let cover = mask[(row * gw + col) as usize];
            if cover == 0 {
                continue;
            }
            let px = x + col as i32;
            if px > limit {
                continue;
            }
            let py = y + row as i32;
            blend(pixels, width, height, px + 1, py + 1, [0, 0, 0], cover / 2);
            blend(pixels, width, height, px, py, color, cover);
        }
    }
}

/// A standing mark from the feet to the head. The position is the player's
/// camera, about eye height, so the feet sit 1.6 m below it.
fn stamp_figure(pixels: &mut [[u8; 4]], width: u32, height: u32, cam: &Cam, person: &Person) {
    let Some((fx, fy)) = project(cam, [person.x, person.y, person.z - 1.6], width, height) else {
        return;
    };
    let Some((hx, hy)) = project(cam, [person.x, person.y, person.z + 0.15], width, height) else {
        return;
    };
    let span = (hy - fy).abs().max(18.0);
    let shoulder = span * 0.16;
    stroke(pixels, width, height, fx, fy, hx, hy, person.color, 7);
    stroke(
        pixels,
        width,
        height,
        hx - shoulder,
        hy + span * 0.28,
        hx + shoulder,
        hy + span * 0.28,
        person.color,
        5,
    );
    fill_disc(pixels, width, height, hx, hy, 11.0, person.color);
}

fn stroke(
    pixels: &mut [[u8; 4]],
    width: u32,
    height: u32,
    x0: f32,
    y0: f32,
    x1: f32,
    y1: f32,
    color: [u8; 3],
    thickness: i32,
) {
    let steps = (x1 - x0).abs().max((y1 - y0).abs()).ceil().max(1.0) as i32;
    for i in 0..=steps {
        let t = i as f32 / steps as f32;
        let x = x0 + (x1 - x0) * t;
        let y = y0 + (y1 - y0) * t;
        for dy in -thickness..=thickness {
            for dx in -thickness..=thickness {
                if dx * dx + dy * dy <= thickness * thickness {
                    blend(
                        pixels,
                        width,
                        height,
                        x as i32 + dx,
                        y as i32 + dy,
                        color,
                        230,
                    );
                }
            }
        }
    }
}

fn fill_disc(
    pixels: &mut [[u8; 4]],
    width: u32,
    height: u32,
    x: f32,
    y: f32,
    radius: f32,
    color: [u8; 3],
) {
    let r = radius.ceil() as i32;
    for dy in -r..=r {
        for dx in -r..=r {
            if (dx * dx + dy * dy) as f32 <= radius * radius {
                blend(
                    pixels,
                    width,
                    height,
                    x as i32 + dx,
                    y as i32 + dy,
                    color,
                    230,
                );
            }
        }
    }
}

/// The title's player mark: a dark disc, a coloured ring, and an arrow in that colour.
fn stamp_blip(
    pixels: &mut [[u8; 4]],
    width: u32,
    height: u32,
    x: f32,
    y: f32,
    angle: f32,
    color: [u8; 3],
) {
    fill_disc(pixels, width, height, x, y, 11.0, color);
    fill_disc(pixels, width, height, x, y, 8.5, [16, 16, 18]);
    stamp_arrow(pixels, width, height, x, y, angle, color);
}

fn stamp_arrow(
    pixels: &mut [[u8; 4]],
    width: u32,
    height: u32,
    x: f32,
    y: f32,
    angle: f32,
    color: [u8; 3],
) {
    let (s, c) = angle.sin_cos();
    let rot = |px: f32, py: f32| (px * c - py * s + x, px * s + py * c + y);
    let tip = rot(0.0, -6.5);
    let left = rot(-4.0, 5.0);
    let right = rot(4.0, 5.0);
    fill_tri(pixels, width, height, tip, left, right, color);
}

fn fill_tri(
    pixels: &mut [[u8; 4]],
    width: u32,
    height: u32,
    a: (f32, f32),
    b: (f32, f32),
    c: (f32, f32),
    color: [u8; 3],
) {
    let min_x = a.0.min(b.0).min(c.0).floor().max(0.0) as i32;
    let max_x = a.0.max(b.0).max(c.0).ceil().min(width as f32 - 1.0) as i32;
    let min_y = a.1.min(b.1).min(c.1).floor().max(0.0) as i32;
    let max_y = a.1.max(b.1).max(c.1).ceil().min(height as f32 - 1.0) as i32;
    let edge = |p: (f32, f32), q: (f32, f32), r: (f32, f32)| {
        (r.0 - p.0) * (q.1 - p.1) - (r.1 - p.1) * (q.0 - p.0)
    };
    let area = edge(a, b, c);
    if area.abs() < 1.0 {
        return;
    }
    for py in min_y..=max_y {
        for px in min_x..=max_x {
            let p = (px as f32 + 0.5, py as f32 + 0.5);
            let w0 = edge(b, c, p);
            let w1 = edge(c, a, p);
            let w2 = edge(a, b, p);
            if w0.signum() == area.signum()
                && w1.signum() == area.signum()
                && w2.signum() == area.signum()
                || w0 == 0.0
                || w1 == 0.0
                || w2 == 0.0
            {
                blend(pixels, width, height, px, py, color, 230);
            }
        }
    }
}

fn blend(
    pixels: &mut [[u8; 4]],
    width: u32,
    height: u32,
    x: i32,
    y: i32,
    color: [u8; 3],
    cover: u8,
) {
    if x < 0 || y < 0 || x as u32 >= width || y as u32 >= height || cover == 0 {
        return;
    }
    let i = y as usize * width as usize + x as usize;
    let dst = &mut pixels[i];
    let a = cover as u32;
    for n in 0..3 {
        let src = color[n] as u32;
        let old = dst[n] as u32;
        dst[n] = ((src * a + old * (255 - a)) / 255) as u8;
    }
    dst[3] = dst[3].saturating_add(cover / 2).max(cover);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn looking_along_y() -> Cam {
        Cam {
            matrix: [
                [1.0, 0.0, 0.0, 0.0],
                [0.0, 0.0, 1.0, 0.0],
                [0.0, -1.0, 0.0, 0.0],
                [0.0, 0.0, 0.0, 1.0],
            ],
            fov_degrees: 90.0,
            aspect: 1.0,
        }
    }

    #[test]
    fn a_point_ahead_and_above_is_above_the_middle() {
        let (x, y) = project(&looking_along_y(), [0.0, 10.0, 1.0], 200, 200).unwrap();
        assert!((x - 100.0).abs() < 1.0, "{x}");
        assert!(y < 100.0, "{y}");
    }

    #[test]
    fn a_point_behind_the_camera_is_not_named() {
        assert!(project(&looking_along_y(), [0.0, -5.0, 0.0], 200, 200).is_none());
    }

    #[test]
    fn a_north_up_map_points_heading_zero_up_the_screen() {
        let plane = larp_hle::mapmouse::MapPlane {
            origin_x: 0.0,
            origin_y: 0.0,
            xx: 100.0,
            xy: 0.0,
            yx: 0.0,
            yy: -100.0,
        };
        let angle = map_facing(plane, 0.0, 0.0, 0.0).unwrap();
        assert!(angle.abs() < 0.05, "{angle}");
    }

    #[test]
    fn someone_ahead_is_up_on_the_minimap() {
        let radar = Radar {
            left: 60.0,
            top: 60.0,
            right: 140.0,
            bottom: 140.0,
        };
        let (_, y) = minimap_point(radar, 0.0, 30.0, 0.0, 120.0).unwrap();
        assert!(y < 100.0, "{y}");
    }

    #[test]
    fn the_chat_window_keeps_five_and_scrolls_toward_older_lines() {
        assert_eq!(chat_window(0, 0), 0..0);
        assert_eq!(chat_window(3, 0), 0..3);
        assert_eq!(chat_window(8, 0), 3..8);
        assert_eq!(chat_window(8, 2), 1..6);
        assert_eq!(chat_window(8, 99), 0..5);
    }

    #[test]
    fn the_chat_sits_above_the_minimap_and_stops_at_mid_screen() {
        let (x, bottom, ceiling) = chat_anchor(1920, 1080, true);
        let radar = minimap_layout(1920, 1080);
        assert!(bottom < radar.top, "{bottom}");
        assert!((ceiling - 540.0).abs() < 1.0, "{ceiling}");
        assert!(bottom > ceiling);
        assert!((x - radar.left).abs() < 1.0, "{x}");
    }

    #[test]
    fn the_chat_takes_the_radar_corner_when_the_radar_is_gone() {
        let (_, bottom, ceiling) = chat_anchor(1920, 1080, false);
        let radar = minimap_layout(1920, 1080);
        assert!((bottom - radar.bottom.min(1072.0)).abs() < 1.0, "{bottom}");
        assert!(bottom > radar.top, "{bottom}");
        assert!((ceiling - 540.0).abs() < 1.0, "{ceiling}");
    }

    #[test]
    fn colours_stay_with_the_player_id() {
        assert_eq!(player_color(1), player_color(1));
        assert_ne!(player_color(1), player_color(2));
    }
}
