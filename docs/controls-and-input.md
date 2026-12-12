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
- Mouse confinement and focus recovery need in-game acceptance on multi-monitor and mixed-DPI setups; see the [current integration record](community-main-06c7b85-2026-12-08.md).

### Window and Fullscreen Modes

- In **F10 → Display**, choose **Window**, **Borderless fullscreen**, or **Exclusive fullscreen**. The choice applies live and is saved for the next start. An explicit `LARP_DISPLAY_MODE` environment variable takes priority over saved settings.
- **Alt+Enter** switches between the original window placement and the last selected fullscreen kind; borderless is the default kind. This shortcut does not overwrite the saved startup choice.
- `LARP_DISPLAY_MODE=exclusive` (or `fullscreen`) now requests DXGI exclusive fullscreen. `borderless` remains a desktop-sized flip-model window. If exclusive entry or its buffer resize fails, the renderer attempts borderless fallback and logs the reason.
- Exclusive mode releases the display on focus loss and requests it again on return. Mouse hiding, confinement and neutral input on focus loss use the existing window hooks.
- Both fullscreen modes keep the selected render/output resolution, upscaler and frame-generation configuration. Display queries and GPU drains run only for transitions/events; no extra rendering pass or steady-state resource rebuild is added. Mode switches can briefly pause while outstanding frames finish. Actual FPS, VRR, HDR and FG behavior still require testing on the user's driver/display; see [implementation and acceptance notes](https://github.com/Zk3619/zlarp/blob/9f4c01d148873159f41e4c0b49f24a7e70145b71/docs/display-modes-2026-12-06.md).

### Native Layout Selection

Set **F10 → Controls → Controller layout** (or `controller_layout=default|classic|left_handed`) to match the game’s native **on-foot** controller preset. This is an explicit setting, not automatic detection. Shift stays sprint, Space stays jump and Ctrl stays crouch. Classic sends A/X/LS for these actions; Default sends LS/A/B; Left-handed sends RS/A/B and exchanges movement/camera sticks plus aim/fire triggers. Menu confirmation remains Enter/Backspace.

### Ordered Action Bindings

The complete [native controller behavior inventory and PC mapping](native-controller-controls.zh-CN.md) covers all 24 native channels, three on-foot presets and the eight supplied contextual previews. F10 lists actions in this order: on-foot/contextual actions, shared navigation and frontend menus, land/water/bicycle, aircraft, additional shortcuts. Both menu styles expose the same action catalogue.

Each action accepts **up to two alternative keys**, including movement and triggers. Actions may share a key; duplicate alternatives within an action collapse to one. Rebinding replaces that slot, and clearing both slots leaves the action unbound. Frontend confirmation/back have their own Enter/Backspace bindings; world actions do not inherit them through the physical A/B channels. There are no extra 1–4, P/M, side-button, cinematic or vehicle firing fallbacks.

Phone back (`phone_cancel`) and world interaction/script-menu back (`interaction_cancel`) are independently configurable, both defaulting to Backspace. Missing entries inherit the existing `cancel` binding; explicit entries replace it, including `none`. The verified script action queries read these bindings without adding keys to the shared crouch/B channel. Paused/frontend script back continues to use `cancel`. Native UI single-action evaluators and two ID-query call sites also read the independent bindings. FRONTEND_ACCEPT (396) and FRONTEND_SELECT (412) use `confirm` even outside pause menus. The exact IDs consumed by each phone page remain unverified; direct physical-button consumers outside the covered boundaries still need separate verification; see [semantic splitting coverage](semantic-action-splitting.zh-CN.md).

Default on-foot keys are WASD movement, mouse/IJKL camera, Shift run/fast swim, Space jump/climb, Ctrl rest/crouch while aiming, F enter vehicle, R melee, Q/Mouse5 cover, Tab/Mouse4 equipment, C/Mouse3 look behind, Mouse2/Z aim and Mouse1/X fire. Eleven verified native actions now have separate rows for melee block/grab, swim dive/surface, parachute deployment/detachment/brakes, quick weapon switching, holstering and context interaction. They initially share the previous keys but can be rebound independently; missing entries inherit the old binding, while explicit entries replace it. The verified native descriptor evaluator and seven script queries use each action's own two slots. Other inline physical-channel readers remain subject to in-game verification.

### Vehicle Controls

With keyboard driving enabled, land/water vehicles and bicycles use W/S for RT/LT, A/D for steering, Shift/Ctrl for the movement stick's up/down, Space for A (handbrake/bicycle sprint), H for B (lights/dodge/bicycle jump), R for X, F for Y, E for horn/boost/bell, LMB for RB firing, Tab/Mouse4 for LB equipment and C/Mouse3 for looking behind. Aircraft have their own rows: Shift/Ctrl acceleration/deceleration, WASD pitch/roll, Q/E yaw, G landing gear, LMB fire, F exit, Tab/Mouse4 equipment and C/Mouse3 look behind. Aircraft A is explicitly unbound because its preview lists no behavior.

These maps replace the complete on-foot map. Cinematic mode and radial wheels keep the selected context's button/trigger bindings; vehicle movement-stick input is neutral while a radial wheel is open. The common navigation and camera rows remain available. Prompt labels come from the same active map as actual input.

Vehicle and frontend detection require verified build 1.0.2.1. Passenger/scripted seats use the on-foot map. F5 temporarily selects the on-foot map; keyboard_driving=0 disables vehicle map selection. The layout selector applies to on-foot presets; the supplied vehicle previews define fixed vehicle channels. Live acceptance of game-specific behavior remains necessary.

Vehicle camera auto-centering can be disabled with vehicle_auto_center=0 or LARP_VEHICLE_AUTO_CENTER=0. An explicit INI value takes priority over the environment setting.

### Customizing Keybinds & Sensitivity (`controls.ini`)

The file is optional. Copy [controls.example.ini](controls.example.ini) beside options.ini as controls.ini and restart for external edits. In F10 → Controls, choose an action, select primary/secondary with Left/Right, press Enter and then the desired key; during capture, Delete clears the selected slot and Esc cancels. Live edits save immediately. Both reset commands use the documented catalogue defaults while retaining the selected native layout and keyboard-driving preference.

Comma-separated values are alternatives, not combinations: `vehicle_fire = Mouse1, Mouse4`. At most the first two distinct valid keys are used. Setting `vehicle_fire = none` clears it even if legacy settings remain. Canonical action names take precedence over older aliases; see the inventory's migration notes. Mouse movement and the world map's pointer gestures remain direct mouse interactions, separate from the two keyboard/button slots.

### File Selection, Encoding and Conflicting Keys

The startup log lists the selected `controls.ini` and searched paths. `LARP_CONTROLS_INI` selects an explicit candidate; discovery also checks beside the effective settings file. On Windows, candidates differing only in case or slash direction are searched once. A present but empty file is valid, and does not produce a missing-file warning.

UTF-8 (with or without BOM) and UTF-16 LE/BE with BOM are supported. Saving strictly decodes existing files and rejects damaged encoding. An explicit empty action binding unbinds it; a missing action inherits defaults. Empty scalar options do not erase an earlier effective value. Writes normalize known aliases to stable keys and use the local save/conflict transaction; they do not replace local backup state with community profile files.

Movement accepts alternatives such as `move_up = W, Up`. Arrow keys may also be shared navigation/D-pad bindings: an alternative is not exclusive ownership of that key. In aircraft mode, generic keyboard camera keys claimed by aircraft actions, movement or triggers are suppressed in both actual input and prompt labels. Shared menu/navigation keys alone do not claim camera keys. Assign distinct keys if simultaneous actions are unwanted.

### PC Profiles, Walking, ADS and Stick Drag

Both F10 menu styles expose **PC action profile**, **ADS sensitivity multiplier** and **Walking speed scale** under Controls. `profile=local|modern|classic|custom` is separate from `controller_layout`. Local/modern retain the local catalogue defaults; classic adds explicit community-style aircraft numpad bindings, P/M and Mouse4/Mouse5 drag bindings. Switching profiles preserves bindings that differ from the previous preset; custom freezes current actions. Reset restores local defaults.

Local defaults leave `walk`, `left_stick_drag` and `right_stick_drag` unbound. Bind them in F10 or controls.ini. Hold a drag key and move the mouse to accumulate a stick position; release to return that stick to neutral. With both drag keys held, the mouse moves only the stick whose key was pressed last and the other stays where it was left, so two-stick puzzles such as hotwiring are set one stick at a time. `stick_drag_range=400` sets pixels to full deflection (20–4000). Drag keys are reserved from ordinary actions outside frontend menus. Drag state clears on mode/configuration/seat changes, menus, map/wheels, capture suspension and real-controller activity; real controller axes retain priority. Windows Alt system chords (`Alt+Enter` / `Alt+Tab` / `Alt+F4`) do not leak into stick-mouse or drag holds.

`ads_sensitivity=1` is the aim-held direct-mouse multiplier on foot/passenger (0.1–2); it does not affect frontend or driving. `walk_scale=0.4` scales on-foot/passenger movement only while the walk key is held (0.05–1), preserving full menu navigation speed. Optional environment overrides are `LARP_ADS_SENS`, `LARP_WALK_KEY`, `LARP_WALK_SCALE` and `LARP_STICK_DRAG_RANGE`. Aircraft keys also accept NumAdd, NumSubtract, NumMultiply, NumDivide and NumDecimal. See [the complete example](controls.example.ini).

### Portable Settings

Use **Import settings / Export settings** on the picture page in either F10 style. Export creates a unique INI beside the active options.ini; import opens the Windows file picker. Imported controls use semantic action names and a layout marker. Community version-1 exports without a layout marker are converted explicitly; incompatible actions are counted and skipped. Environment-fixed, externally changed and preset-owned keys are preserved, as are paths, private settings and preset backups. Three-file saves have a recovery journal; external recovery conflicts stop automatic replacement. Details and remaining runtime checks are in [the completion record](compatibility-completion-2026-12-07.md).

### Showing PC Key-Cap Button Prompts In-Game
With `LARP_PROMPTS=auto` (the default), the recognised icon movie keeps its native controller shapes and adds a keyboard palette. Each supported icon request uses the current bindings and input activity. Disabling keyboard/mouse in F10, or returning to controller input, selects the native icon again; the hook changes final UI call arguments while preserving native icon IDs. Explicit gameplay/on-foot token scopes keep their gameplay keycaps even while paused; explicit frontend tokens use menu keycaps. Unscoped requests and numeric physical-button tokens retain their physical mapping across pause transitions: pause state cannot identify which page owns cached text. Verified native footer records preserve canonical confirmation IDs 396/412 as semantic tokens before text is cached, so those confirmations use the configured confirm key independently of pause state. Ambiguous Back/397 records are not reclassified. Numeric IDs alone do not identify a control diagram; the verified on-foot preview model supplies that explicit scope. Animated native updates carrying -1 keep their existing icon. A prompt already on screen may wait for the game’s next redraw. PlayStation native symbols are selected when a PlayStation controller is detected at startup. Vehicle ignition uses the verified MeterMicrogame property path: inward stick requests display their mapped keys and omit the controller-only arc overlay. Other unverified animated paths retain native pictures. To explicitly enable the keyboard palette, set in `Larp\scripts\runtime\launch.ps1`:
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
5. **Optional Customization** (in `Larp\scripts\runtime\launch.ps1`):
   - `$env:LARP_DS_LIGHTBAR = 'FF0080'` (hex RGB color, or `'off'` to turn off the LED bar)
   - `$env:LARP_DS_TRIGGER_RUMBLE = '1'` (mirrors game rumble motors onto adaptive triggers)
   - `$env:LARP_PROMPTS = 'xbox'` (if you prefer Xbox ABXY icons on a PlayStation pad)

### Capacitive Touchpad Gestures

On the native HID path, DualSense/Edge and DualShock 4 USB/Bluetooth reports support `LARP_DS_TOUCHPAD=auto|on|1` (default): one finger pans the world map, two fingers pinch to zoom, and gameplay swipes send short D-pad pulses. `map` limits gestures to the map; `split` also maps right physical clicks to MENU and left/no-touch clicks to VIEW; `off` disables gestures while preserving physical VIEW clicks. Menu/map transitions and disconnects reset gestures; lift your fingers before starting a fresh gesture. Map hooks require the supported game build 1.0.2.1.

Loading `SDL3.dll` selects the SDL backend instead of the native HID backend. SDL Back and physical touchpad buttons map to VIEW; this does not supply the native capacitive gestures. Do not infer native HID or adaptive-feedback coverage from an SDL button mapping. USB/Bluetooth, reconnects and mixed input still require game acceptance.

---

## 3. Native `mods\` Loader & Trainers (WorldSmith / Z-ROX / Kerosene)

Enhanced `larp.exe` loads `.dll` and `.asi` mods natively at startup — no `xinput1_4.dll` proxy needed:

1. Create a **`mods`** folder inside your `Larp\` folder (`Larp\mods\`).
2. Drop your trainer `.dll` or `.asi` (e.g., `worldsmith.dll`) into `Larp\mods\`.
3. **Z-ROX Controller Hold (`LARP_TRAINER=1`):** When `LARP_TRAINER=1` is set, `larp.exe` maps the shared Z-ROX memory page (`0x5A52_4F58_0000`) so navigating the Z-ROX menu on a gamepad pauses D-Pad / A / B / LB / RB inputs in-game automatically.
4. Set `$env:LARP_NO_MODS = '1'` if you want to temporarily boot with all mods disabled.

When ViceHook loads successfully, it owns ASI loading in its own directory; zlarp avoids loading those ASIs a second time. A failed ViceHook load leaves the local ASI fallback available. This does not delegate ASIs in unrelated directories, or replace the local MFG/sm86/winmm loading rules.

### Wheel-only map mouse

`LARP_MAP_MOUSE=wheel` keeps mouse capture on the map and uses wheel notches for trigger-based zoom. Keyboard navigation and the normal pad button mappings remain available; direct mouse pan/click gestures are disabled in this mode. Focus loss, F10 and active-controller transitions still use the local input router and release rules. USB/Bluetooth and real game map behavior require runtime acceptance.

## zlarp live DualSense settings (0d5e92c compatibility)

F10 → Controls adds adaptive-trigger intensity (Strong/Medium/Weak/Off), lightbar (Dynamic/Off/Blue/Red/Amber/Magenta/White), USB haptics and gain. All labels and descriptions are translated into the eleven supported UI languages. These use the local settings save/import transaction and respect environment locks. Haptics changes require restart if the native audio hook is unavailable; USB actuator audio does not work over Bluetooth. Existing controller/keyboard routing and focus ownership remain in place.

F10 closing now waits for held menu inputs to be released and ignores neutral-stick drift before handing control back. Mouse capture is restored only after observing an open→closed menu transition, with focus/map/suspension checks. Real controller and game verification remains required.

### Input methods (IME)

F10 includes **Block input method** (new menu: Controls → Keyboard; classic menu: Picture). It defaults to on, applies immediately and saves `block_ime = on/off` in `options.ini`. It disables IME composition/candidate windows only for game windows; other applications keep their input methods. Turning it off restores each game window’s original input context. The legacy `LARP_IME_DETACH=0/1` environment override is still supported and takes precedence over the file and F10.
