# Kerosene attribution

The independent `larp-trainer` crate incorporates selected offline trainer
data and behavior from [ACDevkit/Kerosene](https://github.com/ACDevkit/Kerosene),
version 0.10.1-alpha, targeting GTA VI story mode build 1.0.2.1. The upstream
project is MIT licensed; the complete license is in `KEROSENE-LICENSE`.

Included material:

- `data/kerosene-weapons.txt` is derived from Kerosene's weapon data and its
  default weapon definitions.
- `data/kerosene-scenarios.txt` is derived from `animations_data.inc`.
- `data/kerosene-locations.txt` is derived from Kerosene's location catalog.
- `src/weapons.rs`, `src/scenarios.rs`, `src/locations.rs`, and
  `src/map_reveal.rs` are zlarp-native adaptations. They use zlarp's own
  scheduler, menu, configuration, and shared locale catalog rather than
  Kerosene's runtime or menu implementation.

Upstream attribution retained by Kerosene applies to the selected material:

- ViceHook NativeDB declarations: CC BY 4.0, from the ScriptHook VI
  NativeDB and contributors.
- GTA VI Landmarks data: CC BY 4.0, from [gtadb.org](https://gtadb.org) and
  its contributors; this crate only reformats coordinates and region labels.
- Map reveal research credited by Kerosene to Kyuhl.
- Simplified Chinese catalog translations credited by Kerosene to xuanwoa,
  pull request #15. zlarp converts those imported names for its Traditional
  Chinese catalog and keeps all host locale selection in `larp-core`.

Only selected offline modification features are integrated, with parity limits
tracked in `KEROSENE-PORTING-STATUS.md`. This crate includes a partial adapter
for the Kerosene API 1.1 addon format; it does not include Kerosene's online
features, complete addon management and fault isolation, themes, installer, or
separate runtime. This attribution and license information is source-only and
is not shown in the in-game menu.
