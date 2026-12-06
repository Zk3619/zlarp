# Controls, Mouse & Keyboard, DualSense & Trainer Guide

---

## 1. Mouse & Keyboard (`LARP_CONTROLS=auto|mnk|pad`)

Stock `larp` only supported keyboard-as-gamepad buttons with no mouse input. Our **Enhanced Fork (v2+)** adds Raw Input (`WM_INPUT`) mouse camera look, mouse triggers, scroll-wheel cycling, PC keyboard key-cap prompts, and customizable `controls.ini` keybinds.

### Capturing & Releasing the Mouse
- In `auto`, an active physical controller takes priority. Keyboard/mouse mapping returns after the last active pad has been idle for 300 ms, or immediately when it disconnects. `mnk` keeps the configured bindings available regardless of past controller input.
- While captured, a sampled short button/trigger press remains available to the next current pad reading for up to 100 ms. This does not change key bindings, extend mouse movement or generate repeated presses.
- **Capture mouse:** Wait for startup shader compilation to finish, then **left-click inside the game window** (when no controller is active, or anytime when `LARP_CONTROLS=mnk`).
- **Release mouse:** Press **`F10`** (opens the settings overlay) or **`Alt+Tab`** out of the window.
- The Windows pointer stays hidden over the focused game's client area, including the map, pause/settings overlays and controller mode. The map retains its own in-game cursor. This is independent of camera capture: `F6`/`F10` can release confinement without exposing a second Windows pointer. A separate 50 ms timer repairs cursor resets even without mouse movement; Alt+Tab, native dialogs, the title bar and window resizing retain normal system cursors.
- While captured, the cursor stays inside the client area. A 50 ms window timer refreshes the boundary; window movement, resizing, DPI changes and borderless toggles also refresh it. Moving/resizing through the system menu temporarily releases the cursor and restores capture afterward if the game still has focus.
- Losing focus, minimizing or destroying the window releases capture and clears mouse buttons, relative movement and queued wheel actions. The input poll independently checks foreground focus and publishes neutral keyboard/gamepad readings, including clearing pending short taps, so a missed button-up cannot leave gas, brake or movement held in the background. Click inside the focused game window to capture again.
- Mouse confinement and focus recovery need in-game acceptance on multi-monitor and mixed-DPI setups; see the [first integration wave record](pr-integration-wave-1-2026-12-06.md).

### Window and Fullscreen Modes

- In **F10 → Display**, choose **Window**, **Borderless fullscreen**, or **Exclusive fullscreen**. The choice applies live and is saved for the next start. An explicit `LARP_DISPLAY_MODE` environment variable takes priority over saved settings.
- **Alt+Enter** switches between the original window placement and the last selected fullscreen kind; borderless is the default kind. This shortcut does not overwrite the saved startup choice.
- `LARP_DISPLAY_MODE=exclusive` (or `fullscreen`) now requests DXGI exclusive fullscreen. `borderless` remains a desktop-sized flip-model window. If exclusive entry or its buffer resize fails, the renderer attempts borderless fallback and logs the reason.
- Exclusive mode releases the display on focus loss and requests it again on return. Mouse hiding, confinement and neutral input on focus loss use the existing window hooks.
- Both fullscreen modes keep the selected render/output resolution, upscaler and frame-generation configuration. Display queries and GPU drains run only for transitions/events; no extra rendering pass or steady-state resource rebuild is added. Mode switches can briefly pause while outstanding frames finish. Actual FPS, VRR, HDR and FG behavior still require testing on the user's driver/display; see [implementation and acceptance notes](display-modes-2026-12-06.md).

### Native Layout Selection

Set **F10 → Controls → Controller layout** (or `controller_layout=default|classic|left_handed`) to match the game’s native **on-foot** controller preset. This is an explicit setting, not automatic detection. Shift stays sprint, Space stays jump and Ctrl stays crouch. Classic sends A/X/LS for these actions; Default sends LS/A/B; Left-handed sends RS/A/B and exchanges movement/camera sticks plus aim/fire triggers. Menu confirmation remains Enter/Backspace.

### Default PC Keyboard & Mouse Bindings

| Action | Default Key / Mouse Button | Xbox Equivalent |
|---|---|---|
| **Move / Steer** | `W` `A` `S` `D` | Left Stick |
| **Camera Look / Aim** | **Mouse Movement** *(or `I` `J` `K` `L`)* | Right Stick |
| **Shoot / Accelerate (Gas)** | **Left Mouse Button** *(or `X`)* | Right Trigger (`RT`) |
| **Aim / Brake / Reverse** | **Right Mouse Button** *(or `Z`)* | Left Trigger (`LT`) |
| **Sprint** | `Left Shift` | Left Stick Click (`L3`) |
| **Confirm / Accept** | `Enter` | `A` |
| **Jump** | `Space` | `A` |
| **Reload (contextual)** | `R` | `X` |
| **Cancel / Back** | `Backspace` | `B` |
| **Enter / Exit Vehicle** | `F` | `Y` |
| **Interact / Context** | `E` | D-Pad Right |
| **Weapon Wheel** | `Tab` / **Mouse Side Button 4** | Left Bumper (`LB`) |
| **Take Cover** | `Q` / **Mouse Side Button 5** | Right Bumper (`RB`) |
| **Cycle Weapons / D-Pad Left-Right** | **Mouse Scroll Wheel** | D-Pad Left / Right |
| **Crouch / Stealth** | `Left Ctrl` | `B` |
| **Look Behind** | `C` / **Middle Mouse Click** | Right Stick Click (`R3`) |
| **Phone / D-Pad** | `1` `2` `3` `4` *(or Arrow Keys)* | D-Pad Up / Down / Left / Right |
| **Camera Mode / View** | `V` | View / Select |
| **Pause / Map** | `Esc` / `P` / `M` | Menu / Start |
| **Larp Settings Menu** | **`F10`** | — |
| **Larp Performance Overlay** | **`F9`** | — |
| **Borderless Window Toggle** | **`Alt + Enter`** | — |

### Vehicle Controls
- **Keyboard driving** is enabled by default on verified build 1.0.2.1. Land vehicles and boats use `W` / `S` for gas and brake/reverse, and `Shift` / `Ctrl` to lean. Land vehicles use `Space` for handbrake (`A`); boats keep the configured on-foot jump button (Classic X; Default/Left-handed A). Outside a radial wheel, LMB fires `RB` and RMB does not force `LB`. In Cinematic Camera, mouse buttons retain `LT` / `RT` and `Space` retains that jump button. Aircraft use `Q` / `E` for yaw (`X` / `B`), with `Space` as the `RB` firing fallback when Q takes the default firing key.
- Set `keyboard_driving = 0` in `controls.ini` or `LARP_KEYBOARD_DRIVING=0` to disable it. An explicit INI setting takes priority. Both F10 menu styles can change it immediately; `F5` temporarily restores on-foot bindings. Existing explicit `0` settings are preserved. Unsupported builds show unavailable rather than promising a restart will enable the feature.
- **No vehicle camera auto-center** (`vehicle_auto_center = 0`, or `LARP_VEHICLE_AUTO_CENTER=0`): in a vehicle the camera stays where you left it.

Both need build 1.0.2.1 (checked at start). The radial-wheel context fix also requires the direct-camera hook; while a wheel is open, ordinary button actions return and vehicle lean is neutralized. See the [input integration record](input-integration-2026-12-06.md) for sources, validation and remaining hardware checks.

Vehicle actions across non-classic native presets, and contextual reload while aiming, still need in-game acceptance. The layout selector is based on the supplied on-foot controller diagrams.

### Customizing Keybinds & Sensitivity (`controls.ini`)
`controls.ini` is **optional** (defaults work automatically without creating it). To customize bindings or sensitivity:
1. Copy [`docs/controls.example.ini`](controls.example.ini) into your main **`Larp\`** folder and rename it to **`controls.ini`** (next to `options.ini`).
2. Edit any key or sensitivity value and restart the game.

### Showing PC Key-Cap Button Prompts In-Game
With `LARP_PROMPTS=auto` (the default), the recognised icon movie keeps its native controller shapes and adds a keyboard palette. Each supported icon request uses the current bindings and input activity. Disabling keyboard/mouse in F10, or returning to controller input, selects the native icon again; the hook restores the caller’s original icon number after each call. A prompt already on screen may wait for the game’s next redraw. PlayStation native symbols are selected when a PlayStation controller is detected at startup. Animated prompts outside this movie remain native. To explicitly enable the keyboard palette, set in `Larp\bin\launch.ps1`:
```powershell
$env:LARP_PROMPTS = 'keys'
```

---

## 2. PlayStation DualSense / DualSense Edge / DualShock 4

Enhanced `larp.exe` includes **native HID support** over **both USB and Bluetooth** — no third-party remappers needed!

1. **Close DS4Windows and Steam completely** before launching! Both tools intercept or create virtual Xbox controllers that conflict with native HID polling.
2. Connect your DualSense or DualShock 4 via USB or Bluetooth and launch `series-s.cmd` or `series-x.cmd`.
3. **PlayStation Prompts** (`Cross`, `Circle`, `Square`, `Triangle`, `L1`–`R2`, `Touchpad`) activate **automatically** when `LARP_PROMPTS=auto` detects a PlayStation controller.
4. **Adaptive Triggers** (`LARP_DS_TRIGGERS=1`) are enabled by default in `launch.ps1`.
5. **Optional Customization** (in `Larp\bin\launch.ps1`):
   - `$env:LARP_DS_LIGHTBAR = 'FF0080'` (hex RGB color, or `'off'` to turn off the LED bar)
   - `$env:LARP_DS_TRIGGER_RUMBLE = '1'` (mirrors game rumble motors onto adaptive triggers)
   - `$env:LARP_PROMPTS = 'xbox'` (if you prefer Xbox ABXY icons on a PlayStation pad)

---

## 3. Native `mods\` Loader & Trainers (WorldSmith / Z-ROX / Kerosene)

Enhanced `larp.exe` loads `.dll` and `.asi` mods natively at startup — no `xinput1_4.dll` proxy needed:

1. Create a **`mods`** folder inside your `Larp\` folder (`Larp\mods\`).
2. Drop your trainer `.dll` or `.asi` (e.g., `worldsmith.dll`) into `Larp\mods\`.
3. **Z-ROX Controller Hold (`LARP_TRAINER=1`):** When `LARP_TRAINER=1` is set, `larp.exe` maps the shared Z-ROX memory page (`0x5A52_4F58_0000`) so navigating the Z-ROX menu on a gamepad pauses D-Pad / A / B / LB / RB inputs in-game automatically.
4. Set `$env:LARP_NO_MODS = '1'` if you want to temporarily boot with all mods disabled.
