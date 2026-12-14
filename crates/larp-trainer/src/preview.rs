//! Optional appearance artwork for trainer catalog rows.
//!
//! Put PNG/JPEG files beside the trainer data in `previews/<kind>/<key>.png`.
//! The trainer ships no artwork; absent files leave the information card visible.
use std::{
    collections::HashMap,
    path::{Path, PathBuf},
    sync::{Arc, Mutex, OnceLock},
    time::{Duration, Instant},
};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Kind {
    Ped,
    Animal,
    Clothing,
    Weapon,
    Equipment,
    Prop,
    Vehicle,
    Livery,
}
impl Kind {
    pub fn folder(self) -> &'static str {
        match self {
            Self::Ped => "peds",
            Self::Animal => "animals",
            Self::Clothing => "clothing",
            Self::Weapon => "weapons",
            Self::Equipment => "equipment",
            Self::Prop => "props",
            Self::Vehicle => "vehicles",
            Self::Livery => "liveries",
        }
    }
    pub fn label(self) -> &'static str {
        match self {
            Self::Ped => "Character",
            Self::Animal => "Animal",
            Self::Clothing => "Clothing",
            Self::Weapon => "Weapon",
            Self::Equipment => "Equipment",
            Self::Prop => "Prop",
            Self::Vehicle => "Vehicle",
            Self::Livery => "Livery",
        }
    }
}
#[derive(Clone, Debug)]
pub struct Card {
    pub kind: Kind,
    pub name: String,
    pub key: String,
    /// Further names to try when `key` has no file. The shipped artwork and the catalog keys come from
    /// different places: a weapon is listed by its name (`ADB-FRA`, file `weapons/adb-fra.jpg`) while its
    /// slot holds a hash, and a captured vehicle is named by whoever saved it while its picture is the
    /// model's. Both are tried, in that order, so either naming works.
    pub alts: Vec<String>,
    pub detail: String,
    pub tint: Option<u32>,
}
impl Card {
    /// A card with no further names to try.
    pub fn new(kind: Kind, name: impl Into<String>, key: impl Into<String>, detail: impl Into<String>) -> Self {
        Self { kind, name: name.into(), key: key.into(), alts: Vec::new(), detail: detail.into(), tint: None }
    }
    /// The same card, with `key` as a further name to try (once: a repeat is dropped).
    pub fn also(mut self, key: impl Into<String>) -> Self {
        let key = key.into();
        if !key.is_empty() && !self.keys().any(|k| k == key) {
            self.alts.push(key);
        }
        self
    }
    fn keys(&self) -> impl Iterator<Item = &str> {
        std::iter::once(self.key.as_str()).chain(self.alts.iter().map(String::as_str))
    }
}
#[derive(Clone)]
pub struct Image {
    pub width: usize,
    pub height: usize,
    pub bgra: Vec<u32>,
}
static ROOT: OnceLock<PathBuf> = OnceLock::new();
enum Cached {
    Loading,
    Ready(Option<Arc<Image>>, Instant),
}
type Cache = HashMap<(Kind, String), Cached>;
static CACHE: Mutex<Option<Cache>> = Mutex::new(None);
pub fn init(dir: &Path) {
    let _ = ROOT.set(dir.join("previews"));
}
pub fn slug(s: &str) -> String {
    let mut out = String::new();
    for c in s.chars() {
        if c.is_ascii_alphanumeric() {
            out.push(c.to_ascii_lowercase());
        } else if !out.is_empty() && !out.ends_with('-') {
            out.push('-');
        }
    }
    while out.ends_with('-') {
        out.pop();
    }
    out
}
pub fn contextual(title: &str, item: &str) -> Option<Card> {
    let context = format!("{title} {item}").to_ascii_lowercase();
    let kind = if context.contains("animal")
        || context.contains("bird")
        || context.contains("mammal")
    {
        Kind::Animal
    } else if context.contains("vehicle") || context.contains("car") || context.contains("garage") {
        Kind::Vehicle
    } else if context.contains("livery") || context.contains("paint") || context.contains("decal") {
        Kind::Livery
    } else if context.contains("clothing")
        || context.contains("wardrobe")
        || context.contains("outfit")
        || context.contains("wear")
    {
        Kind::Clothing
    } else if context.contains("weapon") || context.contains("gun") || context.contains("ammo") {
        Kind::Weapon
    } else if context.contains("equipment")
        || context.contains("loadout")
        || context.contains("gear")
    {
        Kind::Equipment
    } else if context.contains("prop") || context.contains("object") {
        Kind::Prop
    } else if context.contains("ped") || context.contains("person") || context.contains("character")
    {
        Kind::Ped
    } else {
        return None;
    };
    Some(Card {
        kind,
        name: item.to_owned(),
        key: slug(item),
        alts: Vec::new(),
        detail: title.to_owned(),
        tint: None,
    })
}
pub fn image(card: &Card) -> Option<Arc<Image>> {
    let (kind, key) = (card.kind, card.key.clone());
    let alts = card.alts.clone();
    let cache_key = (kind, key.clone());
    let start = {
        let mut c = CACHE.lock().unwrap_or_else(|e| e.into_inner());
        let c = c.get_or_insert_with(HashMap::new);
        match c.get(&cache_key) {
            Some(Cached::Loading) => false,
            Some(Cached::Ready(Some(image), _)) => return Some(image.clone()),
            Some(Cached::Ready(None, at)) if at.elapsed() < Duration::from_secs(5) => return None,
            _ => {
                if c.len() > 48 {
                    c.clear()
                }
                c.insert(cache_key.clone(), Cached::Loading);
                true
            }
        }
    };
    if start {
        let failed_key = cache_key.clone();
        if std::thread::Builder::new()
            .name("trainer preview".into())
            .spawn(move || {
                let result = load(kind, &key, &alts).map(Arc::new);
                let mut c = CACHE.lock().unwrap_or_else(|e| e.into_inner());
                let c = c.get_or_insert_with(HashMap::new);
                c.insert(cache_key, Cached::Ready(result, Instant::now()));
            })
            .is_err()
        {
            let mut c = CACHE.lock().unwrap_or_else(|e| e.into_inner());
            if let Some(c) = c.as_mut() {
                c.remove(&failed_key);
            }
        }
    }
    None
}

/// The file for `key`, then for each of `alts`: the first one that is there wins.
fn load(kind: Kind, key: &str, alts: &[String]) -> Option<Image> {
    let path = std::iter::once(key)
        .chain(alts.iter().map(String::as_str))
        .find_map(|key| resolve(kind, key))?;
    decode(&path)
}

fn resolve(kind: Kind, key: &str) -> Option<PathBuf> {
    if key.is_empty()
        || !key
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
    {
        return None;
    }
    let root = ROOT.get()?;
    let dir = root.join(kind.folder());
    ["png", "jpg", "jpeg"]
        .into_iter()
        .map(|e| dir.join(format!("{key}.{e}")))
        .find(|p| valid_preview_file(p))
        .or_else(|| {
            // Catalog keys and image names come from different sources. Match
            // their normalized stems so case and separators do not hide a
            // preview (for example, `POLICE-OLD` and `police_old.jpg`).
            let wanted = slug(key);
            let mut candidates = std::fs::read_dir(&dir)
                .ok()?
                .filter_map(Result::ok)
                .filter_map(|entry| {
                    let path = entry.path();
                    if !valid_preview_file(&path) {
                        return None;
                    }
                    let stem = path.file_stem()?.to_str()?;
                    (slug(stem) == wanted).then_some(path)
                })
                .collect::<Vec<_>>();
            candidates.sort_by_key(|path| {
                let ext = path.extension().and_then(|v| v.to_str()).unwrap_or("");
                let rank = match ext.to_ascii_lowercase().as_str() {
                    "png" => 0,
                    "jpg" => 1,
                    "jpeg" => 2,
                    _ => 3,
                };
                (rank, path.file_name().map(|v| v.to_os_string()))
            });
            candidates.into_iter().next()
        })
}

fn valid_preview_file(path: &Path) -> bool {
    let supported = path
        .extension()
        .and_then(|v| v.to_str())
        .is_some_and(|ext| matches!(ext.to_ascii_lowercase().as_str(), "png" | "jpg" | "jpeg"));
    supported
        && std::fs::metadata(path)
            .is_ok_and(|m| m.is_file() && m.len() <= 8 * 1024 * 1024)
}

#[cfg(windows)]
fn decode(path: &Path) -> Option<Image> {
    gdip::decode(path)
}
#[cfg(not(windows))]
fn decode(_: &Path) -> Option<Image> {
    None
}

#[cfg(windows)]
mod gdip {
    use super::Image;
    use std::{ffi::c_void, os::windows::ffi::OsStrExt, path::Path, sync::OnceLock};
    use windows_sys::Win32::System::LibraryLoader::{GetProcAddress, LoadLibraryW};
    const PARGB: i32 = 0x000e200b;
    const OK: i32 = 0;
    #[repr(C)]
    struct StartupInput {
        version: u32,
        callback: *const c_void,
        suppress: i32,
        codecs: i32,
    }
    #[repr(C)]
    struct Rect {
        x: i32,
        y: i32,
        w: i32,
        h: i32,
    }
    #[repr(C)]
    struct BitmapData {
        width: u32,
        height: u32,
        stride: i32,
        format: i32,
        scan0: *mut u8,
        reserved: usize,
    }
    type Proc = unsafe extern "system" fn() -> isize;
    type Startup = unsafe extern "system" fn(*mut usize, *const StartupInput, *mut c_void) -> i32;
    type FromFile = unsafe extern "system" fn(*const u16, *mut *mut c_void) -> i32;
    type Size = unsafe extern "system" fn(*mut c_void, *mut u32) -> i32;
    type Lock =
        unsafe extern "system" fn(*mut c_void, *const Rect, u32, i32, *mut BitmapData) -> i32;
    type Unlock = unsafe extern "system" fn(*mut c_void, *mut BitmapData) -> i32;
    type Dispose = unsafe extern "system" fn(*mut c_void) -> i32;
    struct Api {
        from: FromFile,
        width: Size,
        height: Size,
        lock: Lock,
        unlock: Unlock,
        dispose: Dispose,
    }
    fn api() -> Option<&'static Api> {
        static API: OnceLock<Option<Api>> = OnceLock::new();
        API.get_or_init(|| unsafe {
            let n: Vec<u16> = "gdiplus.dll\0".encode_utf16().collect();
            let m = LoadLibraryW(n.as_ptr());
            if m.is_null() {
                return None;
            }
            let get = |s: &[u8]| GetProcAddress(m, s.as_ptr());
            let startup = std::mem::transmute::<Proc, Startup>(get(b"GdiplusStartup\0")?);
            let a = Api {
                from: std::mem::transmute::<Proc, FromFile>(get(b"GdipCreateBitmapFromFile\0")?),
                width: std::mem::transmute::<Proc, Size>(get(b"GdipGetImageWidth\0")?),
                height: std::mem::transmute::<Proc, Size>(get(b"GdipGetImageHeight\0")?),
                lock: std::mem::transmute::<Proc, Lock>(get(b"GdipBitmapLockBits\0")?),
                unlock: std::mem::transmute::<Proc, Unlock>(get(b"GdipBitmapUnlockBits\0")?),
                dispose: std::mem::transmute::<Proc, Dispose>(get(b"GdipDisposeImage\0")?),
            };
            let input = StartupInput {
                version: 1,
                callback: std::ptr::null(),
                suppress: 0,
                codecs: 0,
            };
            let mut token = 0;
            if startup(&mut token, &input, std::ptr::null_mut()) != OK {
                return None;
            }
            Some(a)
        })
        .as_ref()
    }
    pub fn decode(path: &Path) -> Option<Image> {
        let a = api()?;
        let wide: Vec<u16> = path.as_os_str().encode_wide().chain(Some(0)).collect();
        let mut bmp = std::ptr::null_mut();
        if unsafe { (a.from)(wide.as_ptr(), &mut bmp) } != OK || bmp.is_null() {
            return None;
        }
        let (mut w, mut h) = (0, 0);
        let good = unsafe { (a.width)(bmp, &mut w) == OK && (a.height)(bmp, &mut h) == OK };
        if !good || w == 0 || h == 0 || w > 4096 || h > 4096 {
            unsafe { (a.dispose)(bmp) };
            return None;
        }
        let rect = Rect {
            x: 0,
            y: 0,
            w: w as i32,
            h: h as i32,
        };
        let mut data = BitmapData {
            width: 0,
            height: 0,
            stride: 0,
            format: 0,
            scan0: std::ptr::null_mut(),
            reserved: 0,
        };
        if unsafe { (a.lock)(bmp, &rect, 1, PARGB, &mut data) } != OK || data.scan0.is_null() {
            unsafe { (a.dispose)(bmp) };
            return None;
        }
        let mut pixels = Vec::with_capacity(w as usize * h as usize);
        for y in 0..h as isize {
            let row = unsafe {
                std::slice::from_raw_parts(
                    data.scan0.offset(y * data.stride as isize),
                    w as usize * 4,
                )
            };
            for p in row.chunks_exact(4) {
                pixels.push(
                    u32::from(p[3]) << 24
                        | u32::from(p[0]) << 16
                        | u32::from(p[1]) << 8
                        | u32::from(p[2]),
                );
            }
        }
        unsafe {
            (a.unlock)(bmp, &mut data);
            (a.dispose)(bmp)
        };
        Some(Image {
            width: w as usize,
            height: h as usize,
            bgra: pixels,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::{Card, Kind, slug};

    /// The shipped artwork names a weapon after itself (`weapons/adb-fra.jpg`), while the loadout slot
    /// holds a hash: both are tried, the name first, so the picture shows either way.
    #[test]
    fn a_card_tries_its_name_before_the_hash() {
        let card = Card::new(Kind::Weapon, "ADB-FRA", slug("ADB-FRA"), "")
            .also("0a1b2c3d")
            .also("0a1b2c3d");
        assert_eq!(card.keys().collect::<Vec<_>>(), ["adb-fra", "0a1b2c3d"]);
    }

    /// A captured vehicle is named by whoever saved it and pictured by its model.
    #[test]
    fn a_captured_vehicle_tries_its_name_then_its_model() {
        let card = Card::new(Kind::Vehicle, "My Elegy", slug("My Elegy"), "").also(slug("elegy"));
        assert_eq!(card.keys().collect::<Vec<_>>(), ["my-elegy", "elegy"]);
    }

    /// A repeat of the key itself is not queued twice, and separators normalize the same way the file
    /// names do.
    #[test]
    fn the_primary_key_is_not_repeated_and_separators_normalize() {
        let card = Card::new(Kind::Vehicle, "Elegy", "elegy", "").also("elegy");
        assert_eq!(card.keys().collect::<Vec<_>>(), ["elegy"]);
        assert_eq!(slug("Police Old 2"), "police-old-2");
        assert_eq!(slug("216CStreamer"), "216cstreamer");
    }
}
