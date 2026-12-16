//! Compatibility adapter for the imported trainer's English source labels.
//! Language selection, fallback, catalogs and persistence belong to zlarp.
use std::cell::Cell;

include!("lang_messages.rs");

thread_local! {
    static ENGLISH: Cell<bool> = const { Cell::new(false) };
}

pub(crate) fn message_key(source: &str) -> Option<&'static str> {
    MESSAGES
        .binary_search_by_key(&source, |entry| entry.0)
        .ok()
        .map(|i| MESSAGES[i].1)
        .or_else(|| {
            EXTRA_MESSAGES
                .iter()
                .find(|entry| entry.0 == source)
                .map(|entry| entry.1)
        })
        .or_else(|| {
            CATALOG_MESSAGES
                .iter()
                .find(|entry| entry.0 == source)
                .map(|entry| entry.1)
        })
        .or_else(|| {
            MENU_MESSAGES
                .iter()
                .find(|entry| entry.0 == source)
                .map(|entry| entry.1)
        })
}

const EXTRA_MESSAGES: &[(&str, &str)] = &[
    (
        "Attack, jump, call, and take off when playing as an animal; actions are queued asynchronously.",
        "trainer.animal_controls_description",
    ),
    (
        "Turns animal controls on or off (saved)",
        "trainer.animal_toggle_help",
    ),
    ("Weapons & Equipment", "trainer.weapons_equipment"),
    (
        "loadouts, ammunition and shot effects",
        "trainer.weapons_equipment_description",
    ),
    ("Save current loadout", "trainer.save_current_loadout"),
    ("Cycle loadout", "trainer.cycle_loadout"),
    ("Loadout status", "trainer.loadout_status"),
    ("Infinite weapon ammo", "trainer.infinite_weapon_ammo"),
    ("No reload", "trainer.no_reload"),
    ("One-hit kills", "trainer.one_hit_kills"),
    ("Impact effect", "trainer.impact_effect"),
    ("Explosion size", "trainer.explosion_size"),
    ("Refill all ammo", "trainer.refill_all_ammo"),
    ("Remove all ammo", "trainer.remove_all_ammo"),
    ("Grip", "trainer.grip"),
    ("Vehicle Jump", "trainer.vehicle_jump"),
    ("Vehicle Jump Height", "trainer.vehicle_jump_height"),
    (
        "downforce grip: Left / Right cycles 1x to 5x",
        "trainer.grip_help",
    ),
    (
        "vehicle jump height: Left / Right cycles 1 to 10 m; press J to jump",
        "trainer.vehicle_jump_help",
    ),
    ("vehicle jump started", "trainer.vehicle_jump_started"),
    (
        "only the driver can jump this vehicle",
        "trainer.vehicle_jump_driver_only",
    ),
    (
        "Refill every known weapon's ammo",
        "trainer.refill_all_ammo_help",
    ),
    (
        "Remove all ammo from the player",
        "trainer.remove_all_ammo_help",
    ),
    (
        "Save the weapons you currently carry to loadouts.txt",
        "trainer.save_loadout_help",
    ),
    (
        "Cycle through presets and saved loadouts",
        "trainer.cycle_loadout_help",
    ),
    (
        "Number of saved equipment loadouts",
        "trainer.loadout_status_help",
    ),
    (
        "Refill the current weapon continuously",
        "trainer.infinite_weapon_ammo_help",
    ),
    ("Keep the current magazine full", "trainer.no_reload_help"),
    (
        "Any ped hit by your shot dies immediately",
        "trainer.one_hit_kills_help",
    ),
    (
        "Explosive, incendiary, teleport, delete or force shots",
        "trainer.impact_effect_help",
    ),
    (
        "Explosion scale used by explosive shots",
        "trainer.explosion_size_help",
    ),
    ("addon unavailable", "trainer.addon_unavailable"),
    ("addon item unavailable", "trainer.addon_item_unavailable"),
    ("addon callback panicked", "trainer.addon_callback_panicked"),
    ("no addon directory", "trainer.no_addon_directory"),
    ("No addons found", "trainer.no_addons_found"),
    ("init panicked", "trainer.addon_init_panicked"),
    ("shutdown panicked", "trainer.addon_shutdown_panicked"),
    ("addon init returned", "trainer.addon_init_returned"),
    ("no player", "trainer.no_player"),
    (
        "get in or next to a car first",
        "trainer.get_in_or_next_to_a_car_first",
    ),
    ("get in a car first", "trainer.get_in_a_car_first"),
    (
        "get out of the car first",
        "trainer.get_out_of_the_car_first",
    ),
    ("no vehicle spawned yet", "trainer.no_vehicle_spawned_yet"),
    ("no vehicle", "trainer.no_vehicle"),
    ("no vehicle within 6 m", "trainer.no_vehicle_within_6_m"),
    ("no vehicle within 400 m", "trainer.no_vehicle_within_400_m"),
    ("could not lock", "trainer.could_not_lock"),
    (
        "could not set the wanted level",
        "trainer.could_not_set_wanted_level",
    ),
    (
        "wanted level stays 0 (never wanted or police ignore me is on)",
        "trainer.wanted_level_stays_zero",
    ),
    ("could not heal", "trainer.could_not_heal"),
    ("healed", "trainer.healed"),
    ("car repaired", "trainer.car_repaired"),
    ("car locked", "trainer.car_locked"),
    ("car unlocked", "trainer.car_unlocked"),
    ("this car has no tracker", "trainer.car_has_no_tracker"),
    ("tracker removed", "trainer.tracker_removed"),
    ("removed last spawn", "trainer.removed_last_spawn"),
    (
        "Press again to reset everything",
        "trainer.reset_everything_confirm",
    ),
    ("tank full", "trainer.tank_full"),
    ("flipped", "trainer.flipped"),
    ("boost!", "trainer.boost"),
    ("as filthy as it gets", "trainer.as_filthy_as_it_gets"),
    ("no mission route on the GPS", "trainer.no_mission_route"),
    ("could not seat the player", "trainer.could_not_seat_player"),
    ("in the driver's seat", "trainer.in_drivers_seat"),
    ("the wallet is already full", "trainer.wallet_already_full"),
    ("you are dressed", "trainer.you_are_dressed"),
    ("could not paint", "trainer.could_not_paint"),
    ("could not change finish", "trainer.could_not_change_finish"),
    (
        "this model has no variation presets",
        "trainer.no_variation_presets",
    ),
    ("this model has no part presets", "trainer.no_part_presets"),
    (
        "no unique variants listed for this model",
        "trainer.no_unique_variants",
    ),
    ("could not recolour", "trainer.could_not_recolour"),
    ("could not move your car", "trainer.could_not_move_car"),
    ("your car is right here", "trainer.car_is_right_here"),
    ("teleport failed", "trainer.teleport_failed"),
    ("nobody within 10 m", "trainer.nobody_within_10_m"),
    (
        "nobody within 10 m to save",
        "trainer.nobody_within_10_m_to_save",
    ),
    ("nobody around to copy", "trainer.nobody_to_copy"),
    (
        "could not reach the bodyguards' script",
        "trainer.bodyguards_script_unavailable",
    ),
    ("the bank is already empty", "trainer.bank_already_empty"),
    ("never wanted is on", "trainer.never_wanted_is_on"),
    ("no waypoint set on the map", "trainer.no_waypoint_set"),
    (
        "pick a person first (Favorites, or Browse people)",
        "trainer.pick_person_first",
    ),
    ("spawn failed (see log)", "trainer.spawn_failed_see_log"),
    (
        "static: the real spawn failed",
        "trainer.static_real_spawn_failed",
    ),
    ("spawned", "trainer.spawned"),
    ("drivable", "trainer.drivable"),
    ("could not make her here", "trainer.could_not_make_her_here"),
    (
        "spawn failed (see log): {name}",
        "trainer.spawn_failed_named",
    ),
    ("{name} spawned ({mode})", "trainer.spawned_named_mode"),
    (
        "brought a vehicle from {distance} m (F to enter)",
        "trainer.brought_vehicle_distance",
    ),
    ("wanted level {level}", "trainer.wanted_level"),
    (
        "wanted level {level} of {max}",
        "trainer.wanted_level_of_max",
    ),
    (
        "removed {count} spawned vehicles",
        "trainer.removed_spawned_vehicles",
    ),
    ("wallet: +${amount}", "trainer.wallet_added"),
    ("tank {before} -> {after}", "trainer.tank_level_changed"),
    ("bank ${before} -> ${after}", "trainer.bank_balance_changed"),
    ("the bank is full (${amount})", "trainer.bank_full_amount"),
    ("saved {name} in slot {slot}", "trainer.saved_person_slot"),
    (
        "spawned {made}/{requested} {name}",
        "trainer.spawned_people_count",
    ),
    (
        "{count} bodyguards dismissed",
        "trainer.bodyguards_dismissed",
    ),
    (
        "Press again to empty the bank (the money is gone for good)",
        "trainer.bank_empty_confirm",
    ),
    ("open the menu", "trainer.open_menu_key"),
    ("act on a prompt", "trainer.act_on_prompt_key"),
    ("{0} ({1} not applied)", "trainer.result_not_applied"),
    ("{0} ({1} not installed)", "trainer.result_not_installed"),
    ("not made yours: {0}", "trainer.result_not_made_yours"),
    ("paint {0}", "trainer.result_paint_hash"),
    ("finish {0}", "trainer.result_finish_hash"),
    ("{0}: could not install", "trainer.result_could_not_install"),
    ("time: {0} ({1}:00)", "trainer.result_time"),
    ("dirt colour {0}", "trainer.result_dirt_colour"),
    ("removed {0} ({1} items)", "trainer.result_removed_items"),
    ("remove failed: {0}", "trainer.result_remove_failed"),
    ("call failed: {0}", "trainer.result_call_failed"),
    ("{0}: {1}", "trainer.result_label_value"),
    ("copy failed: {0}", "trainer.result_copy_failed"),
    ("render failed", "trainer.render_failed"),
    ("no log folder", "trainer.no_log_folder"),
    ("prompt shown", "trainer.prompt_shown"),
    (
        "menu open|close|up|down|left|right|back|enter|run|tab|esc|bksp|pgup|pgdn|home|end|rows|search <text>|shot [name] [height]",
        "trainer.menu_command_help",
    ),
];

const MENU_MESSAGES: &[(&str, &str)] = &[
    ("Preview", "trainer.preview"),
    ("Character", "trainer.character"),
    ("Clothing", "trainer.clothing"),
    ("Weapon", "trainer.weapon"),
    ("Equipment", "trainer.equipment"),
    ("Prop", "trainer.prop"),
    ("Building", "trainer.building"),
    ("Vehicle", "trainer.vehicle"),
    ("Livery", "trainer.livery"),
    ("Model", "trainer.model"),
    ("No preview image", "trainer.no_preview_image"),
    ("Loadout weapon slot", "trainer.loadout_weapon_slot"),
    ("Currently Worn", "trainer.currently_worn"),
    ("NPC Inspector", "trainer.npc_inspector"),
    ("Active", "trainer.addon_active"),
    ("Addon Settings", "trainer.addon_settings"),
    ("Addons enabled", "trainer.addons_enabled"),
    ("back on", "trainer.back_on"),
    ("Become selected person", "trainer.become_selected_person"),
    ("Failed", "trainer.addon_failed"),
    ("Landmarks", "trainer.landmarks.label"),
    ("Rescan addons", "trainer.addons_rescan"),
    ("Reload Addon Data", "trainer.addons_reload_data"),
    ("Scenarios", "trainer.scenario.label"),
    ("Stop scenarios", "trainer.scenario.stop"),
    (
        "Community landmark coordinates are approximate. Your vehicle comes along.",
        "trainer.landmarks.about",
    ),
    (
        "Request an ambient scenario on the selected target. The game may reject incompatible animations.",
        "trainer.scenario.about",
    ),
    (
        "Become the Favorites / Browse people selection in single-player. Health and supported weapons are restored; phone and full outfit are not guaranteed. Back to yourself restores the original ped.",
        "trainer.become_selected_person_description",
    ),
    (
        "Browse every protagonist, story character, and NPC by category: Right selects for spawn; Enter becomes them",
        "trainer.browse_every_person_by_category",
    ),
    ("Browse people", "trainer.browse_people"),
    ("Clean recording mode", "trainer.clean_mode.label"),
    (
        "Hides the trainer overlay while recording or capturing game footage",
        "trainer.clean_mode.description",
    ),
    (
        "Browse protagonists, story characters, and NPCs by category; favorites for a quick handoff; Enter becomes them",
        "trainer.browse_people_favorites_description",
    ),
    (
        "Closes the trainer menu; F10 opens zlarp settings",
        "trainer.closes_menu_f10_settings",
    ),
    ("Favorites", "trainer.favorites"),
    ("hazard lights", "trainer.hazard_lights"),
    (
        "Left / Right: favorite protagonists and online characters for spawn, bodyguards, or Become selected person",
        "trainer.favorite_people_controls",
    ),
    (
        "Menu position, current language, keys, reset everything, close trainer menu",
        "trainer.menu_settings_description",
    ),
    ("Muscle", "trainer.muscle"),
    (
        "One-click Mandy handoff. Prefer Browse people or Favorites + Become selected person.",
        "trainer.mandy_handoff_description",
    ),
    (
        "Spawn people and enemies, become a model, copy someone, saved people, bodyguards, nearby",
        "trainer.people_tools_description",
    ),
    ("Trainer action failed", "trainer.action_failed"),
    (
        "Trainer action is still running",
        "trainer.action_still_running",
    ),
];

pub(crate) fn fmt(source: &str, args: &[&dyn std::fmt::Display]) -> String {
    let key = EXTRA_MESSAGES
        .iter()
        .find(|entry| entry.0 == source)
        .map(|entry| entry.1)
        .or_else(|| message_key(source));
    key.map_or_else(
        || source.to_string(),
        |key| larp_core::i18n::format(key, args),
    )
}

/// Formats a source string with `{0}`-style arguments through the shared catalog. Sources that have no table entry
/// resolve by the FNV-1a 64 hash of the English source, the same keys the 0.12 text block uses.
pub(crate) fn format_text(source: &str, args: &[&dyn std::fmt::Display]) -> String {
    let key = message_key(source).map(str::to_string).unwrap_or_else(|| {
        let hash = source.bytes().fold(14695981039346656037u64, |h, b| {
            (h ^ u64::from(b)).wrapping_mul(1099511628211)
        });
        format!("trainer.features.text.{hash:016x}")
    });
    larp_core::i18n::format(&key, args)
}

/// Dynamic labels use the same shared locale and deterministic keys as static rows.
pub(crate) fn text(source:&str)->String {
    if ENGLISH.with(Cell::get){return source.into()}
    message_key(source).and_then(larp_core::i18n::lookup).or_else(||{
        let hash=source.bytes().fold(14695981039346656037u64,|h,b|(h^u64::from(b)).wrapping_mul(1099511628211));
        larp_core::i18n::lookup(&format!("trainer.features.text.{hash:016x}"))
    }).unwrap_or(source).into()
}

pub fn tr(source: &'static str) -> &'static str {
    if ENGLISH.with(Cell::get) {
        return source;
    }
    message_key(source)
        .and_then(larp_core::i18n::lookup)
        .or_else(|| {
            let hash = source.bytes().fold(14695981039346656037u64, |h, b| {
                (h ^ u64::from(b)).wrapping_mul(1099511628211)
            });
            larp_core::i18n::lookup(&format!("trainer.features.text.{hash:016x}"))
        })
        .unwrap_or(source)
}

// Search also accepts the original English vocabulary, without changing the
// process-wide language or disturbing another thread's F10 settings UI.
pub fn english<R>(f: impl FnOnce() -> R) -> R {
    struct Restore(bool);
    impl Drop for Restore {
        fn drop(&mut self) {
            ENGLISH.with(|value| value.set(self.0));
        }
    }
    let _restore = Restore(ENGLISH.with(|value| value.replace(true)));
    f()
}

pub fn active() -> bool {
    larp_core::i18n::language() != "en"
}

pub fn font(default: &'static str) -> &'static str {
    match larp_core::i18n::language() {
        "zh-CN" | "zh-TW" => "Microsoft YaHei UI",
        _ => default,
    }
}

pub fn name() -> &'static str {
    larp_core::i18n::language_name(larp_core::i18n::language()).unwrap_or("English")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn source_labels_resolve_to_sorted_central_message_ids() {
        for pair in MESSAGES.windows(2) {
            assert!(
                pair[0].0 < pair[1].0,
                "message source labels are not sorted: {:?} then {:?}",
                pair[0].0,
                pair[1].0
            );
        }
        for &(source, id) in MESSAGES {
            assert!(id.starts_with("trainer."));
            assert!(
                larp_core::i18n::lookup(id).is_some(),
                "{source}: missing {id}"
            );
            assert_eq!(english(|| tr(source)), source);
        }
        for &(source, id) in EXTRA_MESSAGES {
            assert!(id.starts_with("trainer."));
            assert!(
                larp_core::i18n::lookup(id).is_some(),
                "{source}: missing {id}"
            );
            assert_eq!(english(|| tr(source)), source);
        }
        for &(source, id) in CATALOG_MESSAGES {
            assert!(id.starts_with("trainer.catalog_"));
            assert!(
                larp_core::i18n::lookup(id).is_some(),
                "{source}: missing {id}"
            );
            assert_eq!(english(|| tr(source)), source);
        }
        for &(source, id) in MENU_MESSAGES {
            assert!(id.starts_with("trainer."));
            assert!(
                larp_core::i18n::lookup(id).is_some(),
                "{source}: missing {id}"
            );
            assert_eq!(english(|| tr(source)), source);
        }
    }

    #[test]
    fn english_search_scope_restores_after_unwinding() {
        let _ = std::panic::catch_unwind(|| english(|| panic!("search failed")));
        assert!(!ENGLISH.with(Cell::get));
    }
}
