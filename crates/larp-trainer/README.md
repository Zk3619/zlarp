# zlarp Trainer

`larp-trainer` is the standalone in-game modification menu crate used by the
zlarp GTA VI integration. It adapts the open-source WorldSmith Trainer VI core
to zlarp's existing game-frame callback, owns its hooks and worker lifetime,
and keeps its configuration and log files in the title-specific trainer data
directory supplied by the host.

## Included modification features

The migrated WorldSmith code provides player and character options, weapons,
vehicle spawning and customization, garage helpers, teleport locations,
weather and time controls, wanted-level and police controls, NPC/traffic
options, wallet changes, mission scripts, and related trainer settings.
Optional vehicle, prop, and location name catalogs can be placed beside
`trainer.ini`; without them, features that depend on those catalogs have less
searchable data.

Kerosene's offline trainer data and compatible story-mode actions add the
named weapon catalog, 1,424 scenario animations, 1,414 named landmarks, and
bounded map reveal. The landmark list is bundled as data, while scenario and
weapon actions run through zlarp's script scheduler. The crate also loads
Kerosene API 1.1 `.asi` addons from `<trainer data>/addons` and the game's
`mods` directory, and displays their pages under Addons. This is a partial ABI
port: menu items, callbacks, links, tick callbacks, queued jobs, text prompts,
events, saved item values, addon data/location registration, and addon
management settings are supported. Native addons run in-process; Rust panics
are contained, but Windows SEH faults are not. Kerosene custom theme files are
not imported; the trainer follows zlarp's shared panel style.
See `KEROSENE-PORTING-STATUS.md` for the feature-by-feature status and
`KEROSENE-CREDITS.md` for source, license, and data attribution.

The Menyoo DX12 repository supplied its published SDK, documentation, license,
and language resources, but does not publish its trainer implementation
source. Its MIT-licensed language resources were used to seed menu terms;
Menyoo's proprietary binary implementation was not copied. Multiplayer and
other non-modification features are outside this crate.

## Controls and configuration

- zlarp settings remain on **F10**.
- The trainer menu opens with **F4** by default; **F3** confirms/selects.
- The open and confirm keys are configurable from the trainer settings menu.
- Configuration is stored in `trainer.ini` under the title-specific zlarp
  data directory. For example:

  ```ini
  key_open=F4
  key_act=F3
  ```

Named key values, letters/digits, `Insert`, and legacy hexadecimal virtual-key
values are accepted. **F5–F10** are reserved for zlarp host shortcuts (force
on-foot, cursor lock, first person, vehicle camera auto-center, performance
HUD, settings), so the trainer does not intercept them. Saved `F8`/`F6`
bindings from older builds are rejected and fall back to F4/F3. Old WorldSmith
`settings.txt` preferences are read as a migration fallback and are saved into
`trainer.ini`.

## Languages

The trainer uses zlarp's shared language selection and `locales/*.json`
catalogs. Trainer messages use the stable `trainer.*` key namespace and switch
with the host's F10 language setting. There is no trainer-specific language
setting or fallback policy; untranslated messages use the host catalog's
existing fallback. Key names and configuration values keep their original
format in every language.

## Compatibility and provenance

This migration targets the supported GTA VI build 1.0.2.1. The WorldSmith
source is GPL-3.0-or-later; see `LICENSE` and `WORLDSMITH-CREDITS.md`. The
Menyoo resource attribution and license are recorded in `MENYOO-LICENSE`.
