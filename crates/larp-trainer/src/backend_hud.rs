//! Paint the optional compatibility backend's HUD using the host layered window.
use crate::cpp_backend::Draw;
use std::collections::BTreeMap;
use windows_sys::Win32::{Foundation::SIZE, Graphics::Gdi::*};

fn over(dst: &mut u32, src: u32) {
    let inv = 255 - (src >> 24);
    let channel = |shift: u32| {
        (((src >> shift) & 255) + (((*dst >> shift) & 255) * inv + 127) / 255).min(255) << shift
    };
    *dst = channel(24) | channel(16) | channel(8) | channel(0);
}
fn pixel(rgba: u32, coverage: u32) -> u32 {
    let alpha = (rgba & 255) * coverage / 255;
    alpha << 24
        | ((rgba >> 24) * alpha / 255) << 16
        | ((rgba >> 16 & 255) * alpha / 255) << 8
        | (rgba >> 8 & 255) * alpha / 255
}

pub fn paint(w: i32, h: i32, draws: &[Draw]) -> Vec<u32> {
    let mut pixels = vec![0u32; (w * h) as usize];
    unsafe {
        let screen = GetDC(std::ptr::null_mut());
        let dc = CreateCompatibleDC(screen);
        let mut bi: BITMAPINFO = std::mem::zeroed();
        bi.bmiHeader.biSize = size_of::<BITMAPINFOHEADER>() as u32;
        bi.bmiHeader.biWidth = w;
        bi.bmiHeader.biHeight = -h;
        bi.bmiHeader.biPlanes = 1;
        bi.bmiHeader.biBitCount = 32;
        let mut bits = std::ptr::null_mut();
        let bmp = CreateDIBSection(dc, &bi, DIB_RGB_COLORS, &mut bits, std::ptr::null_mut(), 0);
        let old = if bmp.is_null() {
            std::ptr::null_mut()
        } else {
            SelectObject(dc, bmp)
        };
        let mut fonts = BTreeMap::new();
        SetBkMode(dc, TRANSPARENT as i32);
        SetTextColor(dc, 0x00ff_ffff);
        for draw in draws {
            match draw {
                Draw::Rect(x, y, width, height, c) => {
                    let (l, t) = ((x * w as f32) as i32, (y * h as f32) as i32);
                    let (r, b) = (
                        ((x + width) * w as f32).ceil() as i32,
                        ((y + height) * h as f32).ceil() as i32,
                    );
                    let p = pixel(*c, 255);
                    for row in t.clamp(0, h)..b.clamp(0, h) {
                        for col in l.clamp(0, w)..r.clamp(0, w) {
                            over(&mut pixels[(row * w + col) as usize], p);
                        }
                    }
                }
                Draw::Text(text, x, y, size, c, align) if !bits.is_null() && !bmp.is_null() => {
                    let size = (size * h as f32).round().clamp(1., 512.) as i32;
                    let font = *fonts.entry(size).or_insert_with(|| {
                        let face: Vec<u16> = "Segoe UI\0".encode_utf16().collect();
                        CreateFontW(
                            -size,
                            0,
                            0,
                            0,
                            500,
                            0,
                            0,
                            0,
                            0,
                            0,
                            0,
                            ANTIALIASED_QUALITY as u32,
                            0,
                            face.as_ptr(),
                        )
                    });
                    let prev = SelectObject(dc, font);
                    let text: Vec<u16> = text.encode_utf16().collect();
                    let mut extent: SIZE = std::mem::zeroed();
                    GetTextExtentPoint32W(dc, text.as_ptr(), text.len() as i32, &mut extent);
                    let x = (x * w as f32) as i32
                        - match align {
                            1 => extent.cx / 2,
                            2 => extent.cx,
                            _ => 0,
                        };
                    let y = (y * h as f32) as i32;
                    let (l, t, r, b) = (
                        (x - 2).clamp(0, w),
                        y.clamp(0, h),
                        (x + extent.cx + 3).clamp(0, w),
                        (y + extent.cy + 2).clamp(0, h),
                    );
                    let mask = std::slice::from_raw_parts_mut(bits as *mut u32, pixels.len());
                    for row in t..b {
                        mask[(row * w + l) as usize..(row * w + r) as usize].fill(0);
                    }
                    TextOutW(dc, x, y, text.as_ptr(), text.len() as i32);
                    GdiFlush();
                    for row in t..b {
                        for col in l..r {
                            let i = (row * w + col) as usize;
                            let cov = (mask[i] >> 8) & 255;
                            if cov != 0 {
                                over(&mut pixels[i], pixel(*c, cov));
                            }
                        }
                    }
                    SelectObject(dc, prev);
                }
                _ => {}
            }
        }
        if !old.is_null() {
            SelectObject(dc, old);
        }
        for (_, font) in fonts {
            DeleteObject(font);
        }
        if !bmp.is_null() {
            DeleteObject(bmp);
        }
        DeleteDC(dc);
        ReleaseDC(std::ptr::null_mut(), screen);
    }
    pixels
}

pub fn panel(dst: &mut [u32], w: i32, h: i32, src: &[u32], sw: i32, sh: i32, x: i32, y: i32) {
    for row in 0..sh {
        for col in 0..sw {
            let (dx, dy) = (x + col, y + row);
            if (0..w).contains(&dx) && (0..h).contains(&dy) {
                over(
                    &mut dst[(dy * w + dx) as usize],
                    src[(row * sw + col) as usize],
                );
            }
        }
    }
}
