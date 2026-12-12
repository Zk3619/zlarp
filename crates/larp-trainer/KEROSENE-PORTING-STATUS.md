# Kerosene feature port status

This is a feature-level comparison against the supplied Kerosene 0.10.x
feature list and its API 1.1 addon header. “Partial” means zlarp has related
trainer behavior, but does not claim matching catalogs, controls, edge cases,
or parity with every Kerosene workflow. This document is not a claim that the
entire Kerosene product has been recreated.

| Feature area | Status | zlarp trainer coverage and remaining differences |
| --- | --- | --- |
| Vehicle and ped spawning | Partial | Bundled catalogs contain all 327 Kerosene vehicle models, its category hierarchy, 50 vehicle preset records, and all 2,535 ped models with animal class/habitat groups. Model names and hashes are generated from Kerosene source data and validated against the protagonist model hash. Vehicle spawning enables no-key and no-tracker behavior by default, with saved switches. No-trackers retries component cleanup while preserving the selected vehicle appearance; Kerosene's plain-spawn fallback to a tracker-free preset, clear-spot spacing, saved looks, and full runtime parity remain incomplete. |
| Animal controls | Partial | Animal models may be selected through ped spawning. The Kerosene-compatible attack, jump/take-off, call/warn, and bird-flight actions now queue bounded native jobs against the nearest ped, with saved enable state and localized menu/help text. Exact Kerosene input/pad edges, autonomous flight loop, pounce/knockback/damage behavior, and water/dog-specific handling remain unverified. |
| Player, weapons, and loadouts | Partial | God mode, stamina, ammo, weapons, wanted-level controls, wallet/story options, and weapon loadout actions exist in the trainer. The port now includes Kerosene's four named presets, bounded `loadouts.txt` parsing, temp-file saves, localized names, and asynchronous apply/cycle behavior. Full criminal-profile/relationship lock parity, every weapon/ammo modifier, and an in-menu saved-loadout editor remain unverified. |
| Vehicle options | Partial | Vehicle customization and garage helpers exist, including manual tracker removal, no-key spawn behavior, explicit unlock, refuel, and infinite-fuel toggles. Automatic tracker removal now retries after spawn and is enabled by default. These operations use zlarp's component and game-thread paths, so Kerosene-equivalent results across every vehicle and build are not verified. |
| Bodyguards | Partial | The trainer can create and arm guards. Full follow/ride/stay/fight behavior and Kerosene's restrictions and lifecycle guarantees have not been verified as parity. |
| Wardrobe and saved outfits | Partial | Outfit and character appearance tools exist. The exact 6,311-piece catalog, all-ped live wardrobe editing, NPC-owned clothing inspection, saved outfit semantics, copy-look flow, and Character Looks coverage are not established as a complete port. |
| Body Shape | Partial | The trainer exposes Jason/Lucia body shape data and controls. Kerosene's experimental 36 body sliders, 30 face sliders, size, clothes-fit and bounce controls are not fully ported. |
| NPC Inspector | Partial | Nearby NPC scanning now includes localized `Clone nearest` and `Arm nearby` actions in the bounded action cycle, alongside freeze/invincible/flee/calm/angry/release and nearby clothing actions. Related outfit/model changes and play-as/copy behaviors exist in trainer menus. Kerosene's complete selected-ped inspector action set and full clothing workflow are not present as a parity claim. |
| Director and visuals | Partial | Free camera, time/weather, slow motion, and speedometer-related controls exist. Clean Recording Mode is ported with the Kerosene addon state bit/event and persisted trainer setting; Ghost Observer, all visual controls, and minimap blip coverage are not fully ported. |
| World tools | Partial | Clear-area/traffic controls, teleporting, map reveal, locations, and scenario animations are present. The bundled Kerosene location/scenario lists contain 1,414 and 1,424 records; exact landing behavior and every Kerosene world option are not guaranteed equivalent. |
| Localization | Integrated with zlarp policy | Trainer UI, action results, confirmation prompts, key hints, imported catalog categories, and loader diagnostics use zlarp's shared `larp_core::i18n` language selection and `locales/*.json` catalogs across all 11 supported locales. Missing translations follow zlarp's shared fallback behavior; there is no separate trainer language setting. Addon supplied labels and payload text remain addon owned, while loader state and diagnostics use the shared catalog. |
| Kerosene addon loader | Partial | The loader scans `<trainer data>/addons` and the game's `mods` directory, validates Kerosene API 1.1 metadata, and supports pages, common item kinds, headers, text prompts, typed callbacks, links, tick callbacks, queued jobs, event subscribe/unsubscribe, saved item values, and basic state queries. Active `add_data` / `add_location` registrations and addon data files are normalized into vehicle, ped, scenario, and landmark menus. Regression tests invoke the actual API 1.1 function pointers from the by-value table supplied to addon init, then verify catalog and location parsing; malformed arguments and missing addon context are rejected. The Addon Settings page supports master and per-addon enable switches, rescan, persistence, and restart initialization; disabled addons lose runtime registrations and return `NOT_ACTIVE` from callbacks. API edge-case parity, resource-limit parity, and native fault isolation remain incomplete. |
| Addon fault isolation | Partial | Rust panics from callbacks are caught. Addons are native in-process code; Windows SEH/access violations and arbitrary native faults are not isolated as they are by Kerosene's guarded callback mechanism. |
| Custom themes | Not ported | Kerosene `themes\\*.ini` and its theme-selection behavior are not loaded. |
| Multiplayer and online integrations | Excluded | These are outside the requested trainer modification scope. |

Saved NPC capacity is 20, matching Kerosene's saved-NPC count. The menu open
key defaults to F4 (act/confirm on F3) and is configurable in trainer settings;
F5–F10 stay reserved for zlarp host shortcuts, and F10 settings retain
priority. No Kerosene credits or license text is rendered in-game.

Validation for the current source state: `cargo test -p larp-trainer --all-targets`
passes (57 passed, 1 ignored), including the Kerosene loadout, animal native contract,
and nearby inspector action tests;
`cargo build -p larp-trainer`
passes, `cargo clippy -p larp-trainer --all-targets -- -D warnings` passes
with no warnings, and the `larp-core` i18n completeness tests pass for all 11
locale catalogs. These checks verify the Rust contracts, lint cleanliness,
shared localization catalogs, and build; they do not establish live-game
parity for features still marked Partial.
