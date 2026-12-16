use crate::locate::Game;
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};

static LOADED: AtomicBool = AtomicBool::new(false);
static LAST: Mutex<String> = Mutex::new(String::new());

fn current() -> String {
    let b = |f: &AtomicBool| u8::from(f.load(Ordering::Relaxed));
    format!(
        "toggles={:x}\npeople={}\ntraffic={}\ngod={}\nammo={}\nstamina={}\nnever_wanted={}\nmenu_corner={}\nfly_speed={}\nguards={}\nbody_physics={}\nbody_physics2={}\nkey_open={}\nkey_act={}\nvignette={}\nkey_fp={:x}\npad_fp={:x}\nno_key={}\nno_trackers={}\nclean_mode={}\nanimal_controls={}\npanel_mouse={}\nweapon_infinite={}\nweapon_no_reload={}\nweapon_one_hit={}\nweapon_impact={}\nweapon_explosion_size={}\nweapon_explosion_type={}\nweapon_explosion_sound={}\nvehicle_grip={}\nvehicle_jump_height={}\nvehicle_jump_key={:x}\nvehicle_jump_pad={:x}\nshop_every_slot={}\ntires_bulletproof={}\n",
        crate::toggles::bits(),
        crate::toggles::LEVEL[0].load(Ordering::Relaxed),
        crate::toggles::LEVEL[1].load(Ordering::Relaxed),
        b(&crate::player::GOD),
        b(&crate::player::AMMO),
        b(&crate::player::STAMINA),
        b(&crate::wanted::NEVER),
        crate::menu::CORNER.load(Ordering::Relaxed),
        crate::toggles::FLY_SPEED.load(Ordering::Relaxed),
        crate::people::GUARD_COUNT.load(Ordering::Relaxed),
        crate::jiggle::LEVEL[0].load(Ordering::Relaxed),
        crate::jiggle::LEVEL[1].load(Ordering::Relaxed),
        crate::config::key_name(crate::menu::KEY_OPEN.load(Ordering::Relaxed)),
        crate::config::key_name(crate::menu::KEY_ACT.load(Ordering::Relaxed)),
        crate::toggles::VIGNETTE.load(Ordering::Relaxed),
        crate::hotkey::KEY_FP.load(Ordering::Relaxed),
        crate::hotkey::PAD_FP.load(Ordering::Relaxed),
        b(&crate::vehicle_key::ENABLED),
        b(&crate::vehicle_tracker::ENABLED),
        u8::from(crate::addons::clean_mode()),
        b(&crate::animals::ENABLED),
        u8::from(crate::panel_mouse::enabled()),
        b(&crate::weapons::INFINITE_AMMO),
        b(&crate::weapons::NO_RELOAD),
        b(&crate::weapons::ONE_HIT),
        crate::weapons::IMPACT.load(Ordering::Relaxed),
        crate::weapons::EXPLOSION_SIZE_TENTHS.load(Ordering::Relaxed),
        crate::weapons::EXPLOSION_TYPE.load(Ordering::Relaxed),
        b(&crate::weapons::EXPLOSION_SOUND),
        crate::car::GRIP.load(Ordering::Relaxed),
        crate::car::JUMP_HEIGHT.load(Ordering::Relaxed),
        crate::car::JUMP_KEY.load(Ordering::Relaxed),
        crate::car::JUMP_PAD.load(Ordering::Relaxed),
        u8::from(crate::vehicle_shop::everything()),
        u8::from(crate::vehicle_shop::bulletproof()),
    ) + &crate::progress::settings()
        + &crate::training::settings()
        + &crate::weather::settings()
        + &reputation()
        + &crate::positions::to_settings()
        + &crate::people::saved_to_settings()
}

fn reputation() -> String {
    use crate::character::{BOND, ORIG, TEMPER};
    let orig = ORIG
        .lock()
        .unwrap()
        .map(|o| o.map_or("-".to_string(), |(v, c)| format!("{v},{c}")));
    format!(
        "bond={}
bond_orig={}
temper={},{}
temper_orig={};{}
",
        BOND.load(Ordering::Relaxed),
        crate::character::BOND_ORIG
            .lock()
            .unwrap()
            .map_or("-".to_string(), |v| v.to_string()),
        TEMPER[0].load(Ordering::Relaxed),
        TEMPER[1].load(Ordering::Relaxed),
        orig[0],
        orig[1]
    )
}

pub fn save() {
    if !LOADED.load(Ordering::Relaxed) {
        return;
    }
    let now = current();
    let mut last = LAST.lock().unwrap();
    if *last != now
        && let Some(p) = crate::log::beside("trainer.ini")
    {
        if crate::remember::write(&p, &now).is_err() {
            crate::log!("settings: could not write {}", p.display());
        }
        *last = now;
    }
}

fn read_preferences() -> String {
    let current = crate::log::beside("trainer.ini");
    if let Some(text) = current
        .as_ref()
        .and_then(|p| crate::remember::read_to_string(p).ok())
    {
        return text;
    }
    // Preserve a prior WorldSmith profile when upgrading an existing install.
    crate::log::beside("settings.txt")
        .and_then(|p| crate::remember::read_to_string(p).ok())
        .unwrap_or_default()
}

pub fn load_preferences() {
    let text = read_preferences();
    let get = |k: &str| {
        text.lines()
            .find_map(|l| l.strip_prefix(k)?.strip_prefix('='))
            .map(str::trim)
    };
    let raw_open = get("key_open");
    let raw_act = get("key_act");
    let (open, act) = crate::config::bindings(raw_open, raw_act);
    crate::menu::KEY_OPEN.store(open, Ordering::Relaxed);
    crate::menu::KEY_ACT.store(act, Ordering::Relaxed);
    crate::addons::load_clean_mode(get("clean_mode") == Some("1"));
    // Optional mouse control for the drawn overlays. Only an explicit value
    // overrides the LARP_PANEL_MOUSE startup default; absent keeps the env.
    if let Some(value) = get("panel_mouse") {
        crate::panel_mouse::set_enabled(Some(value == "1"));
    }
    let migrated = raw_open.is_some_and(|v| crate::config::parse_key(v) != Some(open))
        || raw_act.is_some_and(|v| crate::config::parse_key(v) != Some(act));
    if migrated {
        crate::log!(
            "settings: menu keys {} / {} (host keeps F5–F10; older F8/F6 bindings were remapped)",
            crate::config::key_name(open),
            crate::config::key_name(act)
        );
    }
}

pub fn load(g: &Game) {
    let text = read_preferences();
    let get = |k: &str| {
        text.lines()
            .find_map(|l| l.strip_prefix(k)?.strip_prefix('='))
            .map(str::trim)
    };
    let on = |k: &str| get(k) == Some("1");
    crate::vehicle_key::set_enabled(get("no_key").and_then(|v| v.parse().ok()).unwrap_or(true));
    crate::vehicle_tracker::set_enabled(
        get("no_trackers")
            .and_then(|v| v.parse().ok())
            .unwrap_or(true),
    );
    crate::animals::set_enabled(
        get("animal_controls")
            .and_then(|v| v.parse().ok())
            .unwrap_or(true),
    );
    crate::weapons::INFINITE_AMMO.store(on("weapon_infinite"), Ordering::Relaxed);
    crate::weapons::NO_RELOAD.store(on("weapon_no_reload"), Ordering::Relaxed);
    crate::weapons::ONE_HIT.store(on("weapon_one_hit"), Ordering::Relaxed);
    crate::weapons::IMPACT.store(
        get("weapon_impact")
            .and_then(|v| v.parse::<usize>().ok())
            .unwrap_or(0)
            % 6,
        Ordering::Relaxed,
    );
    crate::weapons::EXPLOSION_SIZE_TENTHS.store(
        get("weapon_explosion_size")
            .and_then(|v| v.parse::<usize>().ok())
            .filter(|&v| (1..=100).contains(&v))
            .unwrap_or(10),
        Ordering::Relaxed,
    );
    crate::weapons::EXPLOSION_TYPE.store(
        get("weapon_explosion_type")
            .and_then(|v| v.parse::<usize>().ok())
            .unwrap_or(0)
            .min(80),
        Ordering::Relaxed,
    );
    crate::weapons::EXPLOSION_SOUND.store(
        get("weapon_explosion_sound") != Some("0"),
        Ordering::Relaxed,
    );
    if let Some(v) = get("vehicle_grip").and_then(|v| v.parse::<u32>().ok()) {
        crate::car::GRIP.store(
            if f32::from_bits(v).is_finite() {
                f32::from_bits(v).clamp(1.0, 5.0).to_bits()
            } else {
                1.0f32.to_bits()
            },
            Ordering::Relaxed,
        );
    }
    if let Some(v) = get("vehicle_jump_height").and_then(|v| v.parse::<u32>().ok()) {
        crate::car::JUMP_HEIGHT.store(
            if f32::from_bits(v).is_finite() {
                f32::from_bits(v).clamp(1.0, 10.0).to_bits()
            } else {
                3.0f32.to_bits()
            },
            Ordering::Relaxed,
        );
    }
    crate::car::JUMP_KEY.store(
        get("vehicle_jump_key")
            .and_then(|v| u16::from_str_radix(v, 16).ok())
            .filter(|k| crate::config::valid_key(*k))
            .unwrap_or(0),
        Ordering::Relaxed,
    );
    crate::car::JUMP_PAD.store(
        get("vehicle_jump_pad")
            .and_then(|v| u32::from_str_radix(v, 16).ok())
            .unwrap_or(0),
        Ordering::Relaxed,
    );
    crate::vehicle_shop::set_everything(on("shop_every_slot"));
    crate::vehicle_shop::set_bulletproof(on("tires_bulletproof"));
    crate::progress::restore_locks(
        on("profile_lock_jason"),
        on("profile_lock_lucia"),
        on("relationship_lock"),
    );
    crate::weather::restore(&text);
    let mut bits = get("toggles")
        .and_then(|v| u64::from_str_radix(v, 16).ok())
        .unwrap_or(0);
    if crate::weather::owns_weather() {
        bits &= !(1 << 22);
    }
    let old_bond = bits >> crate::toggles::BOND & 1 == 1;
    crate::toggles::set_bits(bits & !(1 << crate::toggles::BOND));
    crate::toggles::set_vignette(
        get("vignette")
            .and_then(|v| v.parse().ok())
            .unwrap_or(usize::from(bits >> crate::toggles::VIGNETTE_BIT & 1 == 1)),
    );
    if let Some(k) = get("guards").and_then(|v| v.parse::<usize>().ok()) {
        crate::people::GUARD_COUNT.store(k % crate::people::GUARD_SIZES.len(), Ordering::Relaxed);
    }
    {
        use crate::character::{BOND, ORIG, TEMPER};
        let n = |v: &str| v.parse::<usize>().ok().filter(|&k| k <= 4).unwrap_or(0);
        BOND.store(
            if old_bond {
                4
            } else {
                get("bond").map_or(0, n)
            },
            Ordering::Relaxed,
        );
        *crate::character::BOND_ORIG.lock().unwrap() =
            get("bond_orig").and_then(|v| v.parse().ok());
        for (c, v) in get("temper").unwrap_or("").split(',').take(2).enumerate() {
            TEMPER[c].store(n(v), Ordering::Relaxed);
        }
        for (c, v) in get("temper_orig")
            .unwrap_or("")
            .split(';')
            .take(2)
            .enumerate()
        {
            ORIG.lock().unwrap()[c] = v
                .split_once(',')
                .and_then(|(a, b)| Some((a.parse().ok()?, b.parse().ok()?)));
        }
    }
    for (k, key) in ["people", "traffic"].iter().enumerate() {
        crate::toggles::set_level(k, get(key).and_then(|v| v.parse().ok()).unwrap_or(0));
    }
    crate::toggles::FLY_SPEED.store(
        get("fly_speed")
            .and_then(|v| v.parse::<u32>().ok())
            .unwrap_or(1)
            % crate::toggles::FLY.len() as u32,
        Ordering::Relaxed,
    );
    for (p, key) in ["body_physics", "body_physics2"].into_iter().enumerate() {
        crate::jiggle::set(
            g,
            p,
            get(key)
                .and_then(|v| v.parse::<usize>().ok())
                .filter(|&k| k < crate::jiggle::NAMES.len())
                .unwrap_or(2),
        );
    }
    crate::positions::from_settings(&|k| get(k).map(str::to_string));
    crate::people::saved_from_settings(&|k| get(k).map(str::to_string));
    if let Some(k) = get("key_fp")
        .and_then(|v| u16::from_str_radix(v, 16).ok())
        .filter(|&v| v < 0xff)
    {
        crate::hotkey::KEY_FP.store(k, Ordering::Relaxed);
    }
    if let Some(p) = get("pad_fp").and_then(|v| u32::from_str_radix(v, 16).ok()) {
        crate::hotkey::PAD_FP.store(p, Ordering::Relaxed);
    }
    crate::menu::CORNER.store(
        get("menu_corner")
            .and_then(|v| v.parse::<usize>().ok())
            .unwrap_or(0)
            % 4,
        Ordering::Relaxed,
    );
    if let Ok(ped) = crate::game::player_ped(g) {
        for (k, f, set) in [
            (
                "god",
                &crate::player::GOD,
                crate::player::set_god as fn(&Game, u64, bool),
            ),
            ("ammo", &crate::player::AMMO, crate::player::set_ammo),
            (
                "stamina",
                &crate::player::STAMINA,
                crate::player::set_stamina,
            ),
        ] {
            if on(k) {
                f.store(true, Ordering::Relaxed);
                set(g, ped, true);
            }
        }
        if on("never_wanted") {
            crate::wanted::set_never(g, ped, true);
        }
    }
    *LAST.lock().unwrap() = String::new();
    LOADED.store(true, Ordering::Relaxed);
    crate::log!(
        "settings: restored ({} toggles on)",
        crate::toggles::bits().count_ones()
    );
}

pub fn reset_all(g: &Game) -> String {
    use crate::{car, character, esp, outfit, people, player, toggles, wanted};
    crate::progress::reset();
    crate::training::reset();
    toggles::set_bits(0);
    crate::weapons::INFINITE_AMMO.store(false, Ordering::Relaxed);
    crate::weapons::NO_RELOAD.store(false, Ordering::Relaxed);
    crate::weapons::ONE_HIT.store(false, Ordering::Relaxed);
    crate::weapons::IMPACT.store(0, Ordering::Relaxed);
    crate::weapons::EXPLOSION_SIZE_TENTHS.store(10, Ordering::Relaxed);
    crate::weapons::EXPLOSION_TYPE.store(0, Ordering::Relaxed);
    crate::weapons::EXPLOSION_SOUND.store(true, Ordering::Relaxed);
    crate::car::GRIP.store(1.0f32.to_bits(), Ordering::Relaxed);
    crate::car::JUMP_HEIGHT.store(3.0f32.to_bits(), Ordering::Relaxed);
    crate::vehicle_key::set_enabled(true);
    crate::vehicle_tracker::set_enabled(true);
    for k in 0..2 {
        toggles::set_level(k, 0);
    }
    toggles::set_vignette(0);
    toggles::FLY_SPEED.store(1, Ordering::Relaxed);
    if toggles::WEATHER.swap(0, Ordering::Relaxed) != 0 {
        toggles::set_weather(0);
    }
    if let Ok(ped) = crate::game::player_ped(g) {
        for (f, set) in [
            (&player::GOD, player::set_god as fn(&Game, u64, bool)),
            (&player::AMMO, player::set_ammo),
            (&player::STAMINA, player::set_stamina),
        ] {
            if f.swap(false, Ordering::Relaxed) {
                set(g, ped, false);
            }
        }
        if wanted::NEVER.load(Ordering::Relaxed) {
            wanted::set_never(g, ped, false);
        }
    }
    character::pick_bond(0);
    character::pick_temper_for(0, 0);
    character::pick_temper_for(1, 0);
    if people::has_guards() {
        people::dismiss(g);
    }
    if outfit::guards_bare() {
        outfit::toggle_guards(g);
    }
    if outfit::active() {
        outfit::toggle(g);
    }
    if car::AUTOPILOT.load(Ordering::Relaxed) {
        car::autopilot(g);
    }
    if car::HAZARDS.load(Ordering::Relaxed) {
        car::hazards();
    }
    people::reset_picks();
    crate::jiggle::set(g, 0, 2);
    crate::jiggle::set(g, 1, 2);
    crate::body::reset();
    crate::weather::edit(crate::weather::Edit::Reset);
    esp::MODE.store(0, Ordering::Relaxed);
    esp::RANGE.store(1, Ordering::Relaxed);
    crate::addons::effects_off();
    save();
    crate::log!("settings: everything reset");
    "Everything reset to the game's defaults".into()
}

#[cfg(test)]
mod tests {
    #[test]
    fn panel_mouse_choice_is_persisted_in_current() {
        let previous = crate::panel_mouse::enabled();
        crate::panel_mouse::set_enabled(Some(true));
        assert!(super::current().lines().any(|l| l == "panel_mouse=1"));
        crate::panel_mouse::set_enabled(Some(false));
        assert!(super::current().lines().any(|l| l == "panel_mouse=0"));
        crate::panel_mouse::set_enabled(Some(previous));
    }
}

