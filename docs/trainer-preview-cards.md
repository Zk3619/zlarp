# Trainer appearance previews

The trainer can show a preview card for the selected appearance item. Optional images are read from the trainer data directory; no artwork is bundled.

A file is named after the thing it shows, converted to lowercase ASCII, with runs of punctuation replaced by `-`. Both the catalog's own name and the identifier a list row stores are tried, in that order, so a row that is listed as `ADB-FRA` finds `adb-fra.jpg` and a row listed by model identifier finds `<model>.jpg`:

```text
<trainer data directory>/previews/
  peds/<model>.png
  animals/<model>.png
  clothing/<catalog-id-as-8-hex-digits>.png
  weapons/<weapon-name>.png            (also <weapon-hash-as-8-hex-digits>.png)
  equipment/<loadout-name>.png
  props/<model>.png
  vehicles/<model>.png                 (also <saved-vehicle-name>.png)
  liveries/<paint-or-mod-name>.png
```

The same name may be provided as `.jpg` or `.jpeg`. Images larger than 8 MiB or 4096 pixels on either side are ignored. The preview is fitted into the card without changing the game entity. Missing images leave the card's item name and details visible; paint selections show their current color sample.

Cards and the names they try:

| Card | First name | Then |
| --- | --- | --- |
| Spawner row (vehicle, prop, building) | the model identifier (`emerus`) | — |
| Spawner row (ped, animal) | the model name | — |
| Versions | the model identifier | — |
| Captured vehicle | the name it was saved under | the model identifier |
| Loadout weapon slot | the weapon's name (`adb-fra`) | its hash (`0a1b2c3d`) |
| Wardrobe item | the catalog id as 8 hex digits | — |
| Loadout / saved loadout | the loadout's name | — |

The card shows the path it looked for under the name and details, so a missing picture names the file it wanted.
