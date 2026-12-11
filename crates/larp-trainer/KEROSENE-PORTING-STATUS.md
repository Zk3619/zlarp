# Kerosene feature port status

This is a feature-level comparison against the supplied Kerosene 0.10.x
feature list and its API 1.1 addon header. “Partial” means zlarp has related
trainer behavior, but does not claim matching catalogs, controls, edge cases,
or parity with every Kerosene workflow. This document is not a claim that the
entire Kerosene product has been recreated.

| Feature area | Status | zlarp trainer coverage and remaining differences |
| --- | --- | --- |
| Vehicle and ped spawning | Partial | Bundled catalogs contain all 327 Kerosene vehicle models, its category hierarchy, 50 vehicle preset records, and all 2,535 ped models with animal class/habitat groups. Model names and hashes are generated from Kerosene source data and validated against the protagonist model hash. Vehicle spawning enables no-key and no-tracker behavior by default, with saved switches. No-trackers retries component cleanup while preserving the selected vehicle appearance; Kerosene's plain-spawn fallback to a tracker-free preset, clear-spot spacing, saved looks, and full runtime parity remain incomplete. |
| Animal controls | Partial | Animal models may be selected through ped spawning. The Kerosene-specific animal attack, jump, call, and bird-flight controls are not a complete port. |
| Player, weapons, and loadouts | Partial | God mode, stamina, ammo, weapons, wanted-level controls, wallet/story options, and weapon loadout actions exist in the trainer. Kerosene's full criminal-profile/relationship lock behavior and every weapon/ammo modifier are not verified as equivalent; its named saved Loadouts workflow is not complete. |
| Vehicle options | Partial | Vehicle customization and garage helpers exist, including manual tracker removal, no-key spawn behavior, explicit unlock, refuel, and infinite-fuel toggles. Automatic tracker removal now retries after spawn and is enabled by default. These operations use zlarp's component and game-thread paths, so Kerosene-equivalent results across every vehicle and build are not verified. |
| Bodyguards | Partial | The trainer can create and arm guards. Full follow/ride/stay/fight behavior and Kerosene's restrictions and lifecycle guarantees have not been verified as parity. |
| Wardrobe and saved outfits | Partial | Outfit and character appearance tools exist. The exact 6,311-piece catalog, all-ped live wardrobe editing, NPC-owned clothing inspection, saved outfit semantics, copy-look flow, and Character Looks coverage are not established as a complete port. |
| Body Shape | Partial | The trainer exposes Jason/Lucia body shape data and controls. Kerosene's experimental 36 body sliders, 30 face sliders, size, clothes-fit and bounce controls are not fully ported. |
| NPC Inspector | Partial | Nearby NPC scanning, cloning, outfit/model changes, and play-as/copy behaviors exist in related trainer menus. Kerosene's complete selected-ped inspector action set and clothing workflow are not present as a parity claim. |
| Director and visuals | Partial | Free camera, time/weather, slow motion, and speedometer-related controls exist. Ghost Observer, Clean Recording Mode, all visual controls, and minimap blip coverage are not fully ported. |
| World tools | Partial | Clear-area/traffic controls, teleporting, map reveal, locations, and scenario animations are present. The bundled Kerosene location/scenario lists contain 1,414 and 1,424 records; exact landing behavior and every Kerosene world option are not guaranteed equivalent. |
| Localization | Integrated with zlarp policy | Trainer UI and imported catalog categories use zlarp's shared `larp_core::i18n` language selection and `locales/*.json` catalogs across all 11 supported locales. Missing translations follow zlarp's shared fallback behavior; there is no separate trainer language setting. Addon-provided text is owned by the addon and is not automatically translated by zlarp. |
| Kerosene addon loader | Partial | The loader scans `<trainer data>/addons` and the game's `mods` directory, validates Kerosene API 1.1 metadata, and supports pages, common item kinds, typed callbacks, links, tick callbacks, and queued jobs. Text prompts, event subscribe/unsubscribe, addon data and location registration, saved item values, enable/disable/rescan management, and complete Kerosene menu behavior remain unsupported. |
| Addon fault isolation | Partial | Rust panics from callbacks are caught. Addons are native in-process code; Windows SEH/access violations and arbitrary native faults are not isolated as they are by Kerosene's guarded callback mechanism. |
| Custom themes | Not ported | Kerosene `themes\\*.ini` and its theme-selection behavior are not loaded. |
| Multiplayer and online integrations | Excluded | These are outside the requested trainer modification scope. |

Saved NPC capacity is 20, matching Kerosene's saved-NPC count. The menu open
key defaults to F8 and is configurable in trainer settings; zlarp's F10
settings menu retains priority. See `KEROSENE-CREDITS.md` for provenance and
license details.
