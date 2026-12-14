//! Physical controller state supplied by zlarp before menu input suppression.
//! Shared by the Rust feature runtime and the optional compatibility adapter.
use std::sync::Mutex;
#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct Pad {
    pub buttons: u16,
    pub lt: u8,
    pub rt: u8,
    pub lx: i16,
    pub ly: i16,
    pub rx: i16,
    pub ry: i16,
}
static PAD: Mutex<Option<Pad>> = Mutex::new(None);
pub fn feed(pad: Option<Pad>) {
    *PAD.lock().unwrap_or_else(|e| e.into_inner()) = pad;
}
pub fn pad() -> Option<Pad> {
    *PAD.lock().unwrap_or_else(|e| e.into_inner())
}
pub fn buttons(p: Pad) -> u32 {
    u32::from(p.buttons)
        | if p.lt > 60 { crate::hotkey::PAD_LT } else { 0 }
        | if p.rt > 60 { crate::hotkey::PAD_RT } else { 0 }
}
