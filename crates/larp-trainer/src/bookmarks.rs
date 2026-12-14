//! Named 0.11 bookmarks, compatible with the upstream text format.
use crate::{lang::tr, locate::Game};
use std::sync::{Mutex, OnceLock};
#[derive(Clone)]
pub struct Mark {
    pub name: String,
    pub p: [f32; 3],
    pub heading: f32,
}
static MARKS: OnceLock<Mutex<Vec<Mark>>> = OnceLock::new();
static UNDO: Mutex<Vec<Mark>> = Mutex::new(Vec::new());
fn marks() -> &'static Mutex<Vec<Mark>> {
    MARKS.get_or_init(|| {
        Mutex::new(
            crate::log::beside("bookmarks.txt")
                .and_then(|p| std::fs::read_to_string(p).ok())
                .map(|s| {
                    s.lines()
                        .filter(|l| !l.starts_with('#'))
                        .filter_map(|l| {
                            let mut p = l.split('|');
                            let name = p.next()?.to_owned();
                            let xyz = [
                                p.next()?.parse::<f32>().ok()?,
                                p.next()?.parse().ok()?,
                                p.next()?.parse().ok()?,
                            ];
                            let heading = p
                                .next()
                                .and_then(|v| v.parse::<f32>().ok())
                                .unwrap_or(0.)
                                .to_degrees();
                            (xyz.iter().all(|v| v.is_finite()) && heading.is_finite()).then_some(
                                Mark {
                                    name,
                                    p: xyz,
                                    heading,
                                },
                            )
                        })
                        .take(200)
                        .collect()
                })
                .unwrap_or_default(),
        )
    })
}
fn save() -> bool {
    use std::fmt::Write;
    let mut s = String::from("# name|x|y|z|heading (radians)\n");
    for m in marks().lock().unwrap().iter() {
        let _ = writeln!(
            s,
            "{}|{}|{}|{}|{}",
            m.name,
            m.p[0],
            m.p[1],
            m.p[2],
            m.heading.to_radians()
        );
    }
    crate::log::beside("bookmarks.txt").is_some_and(|p| std::fs::write(p, s).is_ok())
}
pub fn list() -> Vec<Mark> {
    marks().lock().unwrap().clone()
}
pub fn undo_count() -> usize {
    UNDO.lock().unwrap().len()
}
pub fn remember(p: [f32; 3], heading: f32) {
    let mut u = UNDO.lock().unwrap();
    u.push(Mark {
        name: String::new(),
        p,
        heading,
    });
    if u.len() > 10 {
        u.remove(0);
    }
}
pub fn forget() {
    UNDO.lock().unwrap().pop();
}
pub fn undo(g: &Game) -> String {
    let Some(m) = UNDO.lock().unwrap().pop() else {
        return tr("No teleport to undo").into();
    };
    if crate::teleport::go(*g, m.p, Some(m.heading), false, false) {
        tr("Back where you were").into()
    } else {
        UNDO.lock().unwrap().push(m);
        tr("Trainer action failed").into()
    }
}
fn clean(name: &str) -> String {
    name.replace(['|', '\r', '\n'], " ")
        .trim()
        .chars()
        .take(64)
        .collect()
}
pub fn capture(g: &Game, name: &str, index: Option<usize>, camera: bool) -> String {
    let Ok(ped) = crate::game::player_ped(g) else {
        return tr("no player").into();
    };
    let (e, _) = crate::menu::carried(g, ped);
    let p = if camera {
        crate::toggles::camera_position()
    } else {
        crate::game::world_position(e)
    };
    let Some(p) = p else {
        return tr("Turn the freecam on first").into();
    };
    let name = clean(name);
    if name.is_empty() {
        return tr("Cancel").into();
    }
    let heading = crate::scriptthread::entity_cmd(g.base, e, 0x91D0AAF83DCF226A, &[])
        .map_or(0., |r| f32::from_bits(r[0] as u32));
    {
        let mut m = marks().lock().unwrap();
        let entry = Mark { name, p, heading };
        if let Some(i) = index {
            let Some(old) = m.get_mut(i) else {
                return tr("Trainer action failed").into();
            };
            *old = entry;
        } else if m.len() < 200 {
            m.push(entry);
        } else {
            return tr("No free slots").into();
        }
    }
    if save() {
        tr("Saved").into()
    } else {
        tr("Save failed").into()
    }
}
pub fn rename(i: usize, name: &str) -> String {
    let name = clean(name);
    if name.is_empty() {
        return tr("Cancel").into();
    }
    {
        let mut m = marks().lock().unwrap();
        let Some(m) = m.get_mut(i) else {
            return tr("Trainer action failed").into();
        };
        m.name = name;
    }
    if save() {
        tr("Saved").into()
    } else {
        tr("Save failed").into()
    }
}
pub fn delete(i: usize) -> String {
    {
        let mut m = marks().lock().unwrap();
        if i < m.len() {
            m.remove(i);
        }
    }
    save();
    tr("Deleted").into()
}
pub fn travel(g: &Game, i: usize) -> String {
    let Some(m) = list().get(i).cloned() else {
        return tr("Trainer action failed").into();
    };
    if crate::teleport::go(*g, m.p, Some(m.heading), false, true) {
        m.name
    } else {
        tr("Trainer action failed").into()
    }
}
pub fn coordinates(g: &Game, text: &str) -> String {
    let v = text
        .replace(',', " ")
        .split_whitespace()
        .map(str::parse::<f32>)
        .collect::<Result<Vec<_>, _>>();
    let Ok(v) = v else {
        return tr("Type two or three numbers, e.g. 120.5 -340 21").into();
    };
    if !(2..=3).contains(&v.len()) || !v.iter().all(|v| v.is_finite()) {
        return tr("Type two or three numbers, e.g. 120.5 -340 21").into();
    }
    if crate::teleport::go(
        *g,
        [v[0], v[1], *v.get(2).unwrap_or(&0.)],
        None,
        v.len() == 2,
        true,
    ) {
        tr("Teleported").into()
    } else {
        tr("Trainer action failed").into()
    }
}
