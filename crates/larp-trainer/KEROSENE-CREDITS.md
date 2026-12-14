# Kerosene attribution

The independent `larp-trainer` crate incorporates selected offline trainer
data and behavior from [ACDevkit/Kerosene](https://github.com/ACDevkit/Kerosene),
up to version 0.12.0-alpha (local commit
`fa6cc9a`; the Rust data catalogs were first imported at 0.11.0-alpha,
`e185d444912bb926d7f6a9d07d6467403c50535e`), targeting GTA VI story mode build 1.0.2.1. The upstream
project is MIT licensed; the complete license is in `KEROSENE-LICENSE`.

Included material:

- `data/kerosene-weapons.txt` is derived from Kerosene's weapon data and its
  default weapon definitions.
- `data/kerosene-scenarios.txt` is derived from `animations_data.inc`.
- `data/kerosene-locations.txt` is derived from Kerosene's location catalog.
- `data/kerosene-weather.tsv` is derived from `weather_types.inc`.
- `src/weapons.rs`, `src/scenarios.rs`, `src/locations.rs`, and
  `src/map_reveal.rs` are zlarp-native adaptations. They use zlarp's own
  scheduler, menu, configuration, and shared locale catalog rather than
  Kerosene's runtime or menu implementation.
- The Rust player progression, weapon/loadout editor, weather and animal
  controls adapt upstream behavior to zlarp's script scheduler and shared UI.
- `native/kerosene/` retains the optional C++ feature backend. Its provenance
  and host adaptations are recorded in `native/kerosene/UPSTREAM.md`.

Upstream attribution retained by Kerosene applies to the selected material:

- ViceHook NativeDB declarations: CC BY 4.0, from the ScriptHook VI
  NativeDB and contributors.
- GTA VI Landmarks data: CC BY 4.0, from [gtadb.org](https://gtadb.org) and
  its contributors; this crate only reformats coordinates and region labels.
- Map reveal research credited by Kerosene to Kyuhl.
- 0.12.0-alpha contributions carried by the synced C++ backend sources:
  Spooner by Kyuhl (pull request #106, from the Spooner addon), Sandbox by
  Gamen0ut (#174, asked for by Randomx6hype in #126), Training Levels from
  Daniel210191's #134 and codeApe-7's #160, muscle/weight attributes from
  Syarx's #100 (after worldsmith), BuckMe transaction from realKarasu's #98
  with Storm's #125, clipboard paste from Gamen0ut's #121, ped categories
  and model names from DurtyFree's gta-vi-data-dumps and the Vice Viewer VI
  name list.
- Simplified Chinese catalog translations credited by Kerosene to xuanwoa,
  pull request #15. zlarp converts those imported names for its Traditional
  Chinese catalog and keeps all host locale selection in `larp-core`.

Only selected offline modification features are integrated, with parity limits
tracked in `KEROSENE-PORTING-STATUS.md`. This crate includes a partial adapter
for the Kerosene API 1.1 addon format. The optional C++ backend retains upstream
addon management; the Rust adapter's remaining differences are documented in
the capability checklist. Online features, themes, installer and the separate
upstream UI are excluded. This attribution and license information is source-only and
is not shown in the in-game menu.
