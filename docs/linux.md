# Linux (Proton) — MAKO frame generation

[MAKO Renderer](https://github.com/eugeniosegala/MAKO) is an optional Vulkan layer that generates frames **outside** `larp`, between vkd3d-proton and the display, from the finished swap-chain images (no depth or motion vectors; any GPU). `larp` does not load MAKO; it only toggles the rate in MAKO's settings file when you choose **Frame generator: mako**.

## Setup

1. Install MAKO (standalone Linux archive); `mako-launch` should be on your `PATH` (often `~/.local/bin/mako-launch`).
2. Copy the example profile:

   ```bash
   mkdir -p ~/.config/larp
   cp linux/mako.example.toml ~/.config/larp/mako.toml
   ```

3. Start the game through `mako-launch` with that config, and set the same path for the Windows process:

   ```bash
   export MAKO_CONFIG="$HOME/.config/larp/mako.toml"
   export MAKO_PROFILE="Larp MAKO FG"
   export LARP_MAKO_CONFIG="$HOME/.config/larp/mako.toml"
   mako-launch wine /path/to/larp.exe run ...
   ```

   `LARP_MAKO_CONFIG` is what `larp.exe` reads under Wine (Linux paths appear as `Z:\...`). Without it, `larp` performs no MAKO file I/O and status reports that MAKO is not configured.

4. In **F10**, pick **mako** as the frame generator and set **Frame generation** (2x–5x; 6x asks MAKO for 5x). While `mako` is selected, none of larp's own generators (DLSS, FSR, MVFG, DittoSR, ANR, Streamline FG) run.

## Windows

`mako` in the menu is refused on native Windows (MAKO is Linux/Proton-only today). The default generator runs; status explains that MAKO needs Linux.

## Status and F9

MAKO writes runtime state beside the config (`runtime-state/*-frame-generation-*.json`). F10 status and the **F9** performance panel (larger layout) show what you asked vs what MAKO reports as active. The headline FPS is the title's present rate; when MAKO generates, the bracketed rate multiplies by MAKO's applied multiplier, and a **MAKO** row shows detail.

Other MAKO options stay in the TOML or `mako-ui`.