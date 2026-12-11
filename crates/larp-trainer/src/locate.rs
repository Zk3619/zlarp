use crate::build::{BUILDS, Build};
use crate::mem::read;

#[derive(Clone, Copy)]
pub struct Game {
    pub base: u64,
    pub build: &'static Build,
}

fn identify(base: u64) -> Option<&'static Build> {
    if read::<u16>(base)? != 0x5a4d {
        return None;
    }
    let pe = base + u64::from(read::<u32>(base + 0x3c)?);
    if read::<u32>(pe)? != 0x0000_4550 || read::<u16>(pe + 0x18)? != 0x20b {
        return None;
    }
    let opt = pe + 0x18;
    let size_of_image: u32 = read(opt + 56)?;
    let (dbg_rva, dbg_size): (u32, u32) = (read(opt + 112 + 6 * 8)?, read(opt + 112 + 6 * 8 + 4)?);
    for k in 0..(dbg_size / 28).min(16) {
        let entry = base + u64::from(dbg_rva) + u64::from(k) * 28;
        if read::<u32>(entry + 12)? != 2 {
            continue;
        }
        let cv = base + u64::from(read::<u32>(entry + 20)?);
        if read::<u32>(cv)? != 0x5344_5352 {
            continue;
        }
        let guid: [u8; 16] = read(cv + 4)?;
        let age: u32 = read(cv + 20)?;
        return BUILDS.iter().find(|b| {
            b.codeview_guid == guid && b.codeview_age == age && b.size_of_image == size_of_image
        });
    }
    None
}

pub fn at(base: u64) -> Option<Game> {
    identify(base).map(|build| Game { base, build })
}
