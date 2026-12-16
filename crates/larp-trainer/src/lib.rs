#![allow(dead_code)]

/// Whether the trainer should do nothing but watch. `inert.ini` beside the trainer's own files, holding the single
/// line `inert=1`, stops the per-frame pipeline at the top of the tick: no module runs, no native is called, no
/// memory is read or written — except the car watch, which keeps logging stops so the run still answers the
/// question it was started for.
///
/// It exists for one comparison, and it is the only one left: the car stops dead at the end of a normal frame with
/// its whole frame's travel behind it, nothing within reach, the road streamed in, no damage, no script write and no
/// long frame. Every one of those has been ruled out by measurement. What has not been ruled out is the trainer
/// merely being present. Two runs of the same road — one with this file, one without — settle it, and nothing else
/// does.
pub(crate) fn inert() -> bool {
    static INERT: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *INERT.get_or_init(|| {
        crate::log::beside("inert.ini")
            .and_then(|p| std::fs::read_to_string(p).ok())
            .is_some_and(|text| text.lines().any(|l| l.trim() == "inert=1"))
    })
}

/// Whether the tick's module `part` runs. `parts.ini` beside the trainer's own files, holding one line
/// `run=toggles,car`, runs those modules of the tick and nothing else; without the file, or with an empty
/// `run=`, every module runs, which is the normal case.
///
/// It exists because [`inert`] answered its question and left a narrower one: with the whole pipeline off the car
/// no longer stops dead, so a module of the tick is what takes its speed away at the end of a frame, and the log
/// cannot say which — the car's velocity is set to zero between two of our own passes, and the natives that could
/// do it are called by nine modules. Bisecting by rebuild would be nine runs and nine builds. This is nine runs of
/// one edited text file: name half the modules, drive until a stop appears, then name the half of that half.
pub(crate) fn runs(part: &str) -> bool {
    // The car watch is the instrument the narrowing is for, so it runs whatever `parts.ini` says: a narrowed run
    // that logged no `car stop` would be read as "not the culprit" when it only meant the watch was off. It is
    // already proven innocent — `inert=1` runs it alone and the car does not stop dead.
    if part == "motion" {
        return true;
    }
    match narrowed_parts() {
        None => true,
        Some(names) => names.iter().any(|name| name == part),
    }
}

/// The modules `parts.ini` names, lower-cased, or `None` when it names none (the whole tick runs).
pub(crate) fn narrowed_parts() -> Option<&'static [String]> {
    static PARTS: std::sync::OnceLock<Option<Vec<String>>> = std::sync::OnceLock::new();
    PARTS
        .get_or_init(|| {
            let text = std::fs::read_to_string(crate::log::beside("parts.ini")?).ok()?;
            let mut names: Vec<String> = Vec::new();
            for line in text.lines() {
                // `;` starts a comment, as in the other ini files here.
                let line = line.split(';').next().unwrap_or("").trim();
                let Some(list) = line.strip_prefix("run=") else {
                    continue;
                };
                names.extend(
                    list.split(',')
                        .map(|name| name.trim().to_ascii_lowercase())
                        .filter(|name| !name.is_empty()),
                );
            }
            (!names.is_empty()).then_some(names)
        })
        .as_deref()
}

pub(crate) fn guard<R: Default>(what: &'static str, f: impl FnOnce() -> R) -> R {    std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)).unwrap_or_else(|e| {
        static SEEN: std::sync::Mutex<Vec<&'static str>> = std::sync::Mutex::new(Vec::new());
        let mut seen = SEEN.lock().unwrap_or_else(|p| p.into_inner());
        if !seen.contains(&what) {
            seen.push(what);
            let msg = e
                .downcast_ref::<String>()
                .cloned()
                .or_else(|| e.downcast_ref::<&str>().map(|s| s.to_string()))
                .unwrap_or_default();
            log!("error: {what} panicked (caught, the game keeps running): {msg}");
        }
        R::default()
    })
}

mod bindings;
mod bodyguards;
mod remember;
mod addons;
mod animals;
mod backend_hud;
mod body;
mod build;
mod car;
mod car_reach;
mod character;
mod cpp_backend;
mod esp;
mod feature_menu;
mod game;
mod gamethread;
mod garage;
mod hotkey;
mod input;
mod jiggle;
mod lang;
mod locate;
mod locations;
mod log;
mod map_reveal;
mod mem;
mod menu;
mod mission;
mod motion;
pub mod panel_mouse;
mod multiplayer;
mod natives;
mod outfit;
mod people;
mod player;
mod abilities;
mod director;
mod speedometer;
mod visuals;
mod heat;
mod world_controls;
mod autodrive;
mod vehmods;
mod vehicle_brake;
mod vehicle_custom;
mod vehicle_fuel;
mod vehicle_shop;
mod vehicle_saved;
mod vehicle_spawn;
mod vehicle_archive;
mod positions;
mod preview;
mod progress;
mod training;
mod hashspawn;
mod props;
mod scenarios;
mod scriptspawn;
mod scriptthread;
mod settings;
mod shot;
mod spawn;
mod swap;
mod toggles;
mod vehicle_key;
mod vehicle_tracker;
mod vmhook;
mod wallet;
mod wanted;
mod weapons;
mod weather;
mod world;

pub use multiplayer::LocalVehicle as MultiplayerLocalVehicle;
pub use multiplayer::Player as MultiplayerPlayer;
pub use multiplayer::SharedVehicle as MultiplayerVehicle;

use std::path::Path;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};
use std::thread::JoinHandle;
use std::time::Duration;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::GetAsyncKeyState;

mod appearance;
mod failsafe;
mod reset;
mod inspector;
mod wardrobe;
mod inventory;
mod wearlook;
mod bodyshape;
mod bookmarks;
pub mod config;
mod foreign;
mod metaped;
mod posehook;
mod teleport;
mod asplayer;

static STOP: AtomicBool = AtomicBool::new(false);
static STARTED: AtomicBool = AtomicBool::new(false);
static SETTINGS_OPEN: AtomicBool = AtomicBool::new(false);
static ACTIVE: AtomicBool = AtomicBool::new(false);
/// Published for host-poll nav (`pump_host_keys`), same Game the worker uses.
static HOST_GAME: std::sync::Mutex<Option<locate::Game>> = std::sync::Mutex::new(None);

#[derive(Default)]
struct OpenKeyLatch {
    held: AtomicBool,
    requested: AtomicBool,
}

impl OpenKeyLatch {
    fn observe(&self, down: bool) {
        if down {
            if !self.held.swap(true, Ordering::AcqRel) {
                self.requested.store(true, Ordering::Release);
            }
        } else {
            self.held.store(false, Ordering::Release);
        }
    }

    fn take(&self) -> bool {
        self.requested.swap(false, Ordering::AcqRel)
    }

    fn reset(&self) {
        self.held.store(false, Ordering::Release);
        self.requested.store(false, Ordering::Release);
    }
}

static OPEN_KEY: OpenKeyLatch = OpenKeyLatch {
    held: AtomicBool::new(false),
    requested: AtomicBool::new(false),
};

static ACT_KEY: OpenKeyLatch = OpenKeyLatch {
    held: AtomicBool::new(false),
    requested: AtomicBool::new(false),
};

/// F12 — SixM online panel toggle (same host latch style as F10 / trainer open).
static ONLINE_TOGGLE: OpenKeyLatch = OpenKeyLatch {
    held: AtomicBool::new(false),
    requested: AtomicBool::new(false),
};

const VK_F12: u16 = 0x7b;

/// Trainer lifetime owned by the host, dropped before the mapped title image.
/// Only one runtime may be started in a process (upstream native tables are cached).
pub struct Runtime {
    worker: Option<JoinHandle<()>>,
}

impl Runtime {
    /// Start against the exact title image the host has already identified.
    ///
    /// # Safety
    /// `base` must name a complete, live mapped PE image. Its storage and title
    /// code must remain valid until this runtime is dropped. Call before starting
    /// title threads, after installing the host's `after_game_tick` callback.
    pub unsafe fn start(base: usize, directory: &Path) -> Result<Self, String> {
        let g =
            locate::at(base as u64).ok_or("trainer: unsupported image (requires build 1.0.2.1)")?;
        std::fs::create_dir_all(directory).map_err(|e| format!("trainer directory: {e}"))?;
        if STARTED.swap(true, Ordering::AcqRel) {
            return Err("trainer: a runtime was already started in this process".into());
        }
        log::init(directory.to_owned());
        preview::init(directory);
        let mods_dir = std::env::current_exe()
            .ok()
            .and_then(|p| p.parent().map(|p| p.join("mods")));
        cpp_backend::init(&g, directory)?;
        progress::init(&g);
        training::init(&g);
        weather::init(g.base);
        bodyshape::init(g, directory);
        if !cpp_backend::enabled() {
            addons::load(directory, mods_dir.as_deref());
        }
        settings::load_preferences();
        STOP.store(false, Ordering::Release);
        gamethread::install(&g);
        // Bind native handlers while title code is still stopped.
        scriptthread::install(&g);
        ACTIVE.store(true, Ordering::Release);
        let worker = match std::thread::Builder::new()
            .name("larp-trainer".into())
            .spawn(move || {
                guard("trainer worker", || run(g));
                ACTIVE.store(false, Ordering::Release);
            }) {
            Ok(worker) => worker,
            Err(e) => {
                ACTIVE.store(false, Ordering::Release);
                let _ = scriptthread::call(teleport::shutdown);
                scriptthread::remove();
                gamethread::remove();
                return Err(format!("trainer worker: {e}"));
            }
        };
        Ok(Self {
            worker: Some(worker),
        })
    }
}

impl Drop for Runtime {
    fn drop(&mut self) {
        STOP.store(true, Ordering::Release);
        menu::close();
        spawn::cancel();
        map_reveal::cancel();
        if let Some(worker) = self.worker.take() {
            let _ = worker.join();
        }
        addons::shutdown();
        settings::save();
        guard("trainer shutdown", || {
            vehicle_fuel::shutdown();
            wallet::restore();
            toggles::shutdown();
            toggles::vignette_off();
            spawn::release_all();
            outfit::release_kits();
        });
        let _ = scriptthread::call(teleport::shutdown);
        scriptthread::remove();
        bodyshape::shutdown();
        cpp_backend::stop();
        gamethread::remove();
        jiggle::remove();
        vmhook::remove();
        menu::remove();
        esp::remove();
        *HOST_GAME.lock().unwrap_or_else(|e| e.into_inner()) = None;
        ACTIVE.store(false, Ordering::Release);
    }
}

/// Called by the host's existing game-thread hook; no second tick detour.
pub fn after_game_tick() {
    gamethread::on_tick();
}

/// Publish the latest authenticated-session player states for bounded local
/// ped rendering. Server input is data only; native calls remain local and fixed.
pub fn sync_multiplayer_players(players: Vec<MultiplayerPlayer>) {
    multiplayer::publish(players);
}

pub fn sync_multiplayer_vehicles(vehicles: Vec<MultiplayerVehicle>) {
    multiplayer::sync_vehicles(vehicles);
}

/// Gate all multiplayer-only model and remote-ped behavior on an authenticated session.
pub fn set_multiplayer_online(online: bool) {
    multiplayer::set_online(online);
}

/// Curated Favorites shared by the in-game online panel and trainer's quick picker.
pub fn multiplayer_model_options() -> &'static [(&'static str, u64)] {
    &people::ONLINE_MODELS
}

/// Full ped catalog grouped by top-level category (protagonists first) for the online character browser.
pub fn multiplayer_model_catalog() -> &'static [(String, Vec<(String, u64)>)] {
    people::model_catalog()
}

/// Translate a vehicle or ped catalog category using the trainer's shared labels.
pub fn multiplayer_catalog_label(category: &str) -> String {
    menu::catalog_group_label(category)
}

/// Latest game-thread sample of the actual local ped, including its model.
pub fn multiplayer_local_player() -> Option<MultiplayerPlayer> {
    multiplayer::local_player()
}

/// Current local game vehicle sample, if the player's ped is seated.
pub fn multiplayer_local_vehicle() -> Option<multiplayer::LocalVehicle> {
    multiplayer::local_vehicle()
}

pub fn multiplayer_shared_vehicle_id(handle: [u64; 2]) -> Option<u16> {
    multiplayer::shared_vehicle_id(handle)
}

/// Queue the server-selected character model for application on the game script thread.
pub fn request_multiplayer_model(model: u64) {
    multiplayer::request_local_model(model);
}

/// Queue the online panel's character choice as a look: a protagonist wears
/// the selected model's outfit (Match Body may switch Jason/Lucia first), but
/// the selected model is still what the server and the other players see.
pub fn request_multiplayer_look(model: u64) {
    multiplayer::request_local_look(model);
}

/// Whether the selected model's look is on a protagonist now. The online panel
/// uses this instead of comparing the local ped's model: after a look the ped
/// is Jason or Lucia while the replicated model remains the selected one.
pub fn look_applied(model: u64) -> bool {
    wearlook::wearing(model)
}

/// Pick a ped model from the game's own table for a headless test player, so
/// every simulated player shows up as a different in-game character. The
/// server only has six default models; the game table is the wider source.
/// Returns `None` when the table is unavailable (no game data installed).
pub fn random_test_player_model() -> Option<u64> {
    let models = crate::people::models();
    if models.is_empty() {
        return None;
    }
    static SEED: AtomicU64 = AtomicU64::new(0);
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos() as u64)
        .unwrap_or(0);
    let known: Vec<u64> = models
        .iter()
        .filter(|(_, name)| name != "?")
        .map(|(model, _)| *model)
        .collect();
    if known.is_empty() {
        return None;
    }
    let mut x = now ^ SEED.fetch_add(0x9e37_79b9_7f4a_7c15, Ordering::Relaxed);
    x |= 1;
    x ^= x << 13;
    x ^= x >> 7;
    x ^= x << 17;
    Some(known[(x as usize) % known.len()])
}

/// Sync SixM online panel open state with host input (same role as F10's
/// `menu_open`: open ⇒ feed+block, closed ⇒ neither).
pub fn set_online_panel_open(open: bool) {
    menu::set_online_input_capture(open);
    if !open {
        panel_mouse::clear(panel_mouse::Panel::Online);
    }
}

/// Whether the SixM online panel is open and owns keyboard like F10.
pub fn online_panel_open() -> bool {
    menu::online_input_capture()
}

/// Backward-compatible alias used by the gameinput block check.
pub fn online_input_captured() -> bool {
    online_panel_open()
}

/// Consume one keyboard press for the online panel (fed from host gameinput).
pub fn take_online_key() -> Option<(u16, bool)> {
    menu::take_online_key()
}

/// F12 edge from the same host poll as F10 — SixM toggles the online panel.
pub fn take_online_toggle() -> bool {
    ONLINE_TOGGLE.take()
}

pub(crate) fn reset_online_toggle() {
    ONLINE_TOGGLE.reset();
}

/// Close the trainer menu (F12 / F10 opening another overlay).
pub fn close_menu() {
    OPEN_KEY.reset();
    ACT_KEY.reset();
    menu::close();
}

/// Host overlay toggle keys (F10 / trainer open+act / F12) — window sinks must
/// not swallow these so every overlay stays reachable like F10.
pub fn is_host_overlay_toggle(vk: u8) -> bool {
    let vk = u16::from(vk);
    vk == 0x79
        || vk == VK_F12
        || vk == menu::KEY_OPEN.load(Ordering::Relaxed)
        || vk == menu::KEY_ACT.load(Ordering::Relaxed)
}

/// Host weather recovery yields while the user selected weather or No rain.
pub fn owns_weather() -> bool {
    ACTIVE.load(Ordering::Acquire) && toggles::owns_weather()
}

pub fn is_open() -> bool {
    ACTIVE.load(Ordering::Acquire) && menu::is_open() && !SETTINGS_OPEN.load(Ordering::Acquire)
}

/// Display the effective menu binding after trainer preferences load.
pub fn open_key() -> String {
    config::key_name(menu::KEY_OPEN.load(Ordering::Relaxed))
}

/// F10 settings always take priority over trainer and online (same as before).
pub fn set_settings_open(open: bool) {
    SETTINGS_OPEN.store(open, Ordering::Release);
    if open {
        OPEN_KEY.reset();
        ACT_KEY.reset();
        ONLINE_TOGGLE.reset();
        menu::close();
        menu::set_online_input_capture(false);
    }
}

pub(crate) fn take_open_request() -> bool {
    OPEN_KEY.take()
}

pub(crate) fn take_act_request() -> bool {
    ACT_KEY.take()
}

/// Host gameinput poll — same path as F10 (`menu_input` → raw_vks).
///
/// F3/F4 (trainer), F12 (online), and F10 (settings, handled beside this) each
/// edge-toggle independently. Opening one overlay closes the others; there is
/// no separate sticky "capture vs panel" mutex.
pub fn blocks_input(keys: &[u8]) -> bool {
    if !ACTIVE.load(Ordering::Acquire) || SETTINGS_OPEN.load(Ordering::Acquire) {
        return false;
    }
    let open_vk = menu::KEY_OPEN.load(Ordering::Relaxed);
    let act_vk = menu::KEY_ACT.load(Ordering::Relaxed);
    let opening = keys.iter().any(|&k| u16::from(k) == open_vk);
    let acting = keys.iter().any(|&k| u16::from(k) == act_vk);
    let f12 = keys.iter().any(|&k| u16::from(k) == VK_F12);
    // Always arm every overlay toggle (F10-style). Exclusivity is applied when
    // the edge is taken — never by muting another overlay's latch.
    OPEN_KEY.observe(opening);
    ACT_KEY.observe(acting);
    ONLINE_TOGGLE.observe(f12);
    // Apply open/close on this poll — same timing as F10 — so a busy trainer
    // worker cannot leave the latch pending and the menu feeling dead in-game.
    if OPEN_KEY.take() {
        menu::toggle_open_from_host();
    }
    let was_capturing=bindings::capturing();
    if !cpp_backend::enabled(){bindings::observe(keys);}
    if was_capturing||bindings::capturing(){return true}
    menu::feed_host_keys(keys);
    menu::feed_online_host_keys(keys);
    // Apply nav on this poll (F10-style) — do not wait for the worker.
    if is_open()
        && let Ok(guard) = HOST_GAME.lock()
        && let Some(g) = *guard
    {
        menu::pump_host_keys(&g);
    }
    is_open() || online_panel_open() || opening || f12
}

pub(crate) fn pressed(vk: u16) -> bool {
    !SETTINGS_OPEN.load(Ordering::Acquire)
        && game_focused()
        && unsafe { GetAsyncKeyState(vk as i32) as u16 & 0x8000 != 0 }
}

pub(crate) fn game_focused() -> bool {
    use windows_sys::Win32::System::Threading::GetCurrentProcessId;
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        GetForegroundWindow, GetWindowThreadProcessId,
    };
    let mut pid = 0u32;
    unsafe { GetWindowThreadProcessId(GetForegroundWindow(), &mut pid) };
    pid == unsafe { GetCurrentProcessId() }
}

pub(crate) fn nap(d: Duration) -> bool {
    let end = std::time::Instant::now() + d;
    while std::time::Instant::now() < end {
        if STOP.load(Ordering::Acquire) {
            return false;
        }
        let left = end.saturating_duration_since(std::time::Instant::now());
        if left.is_zero() {
            break;
        }
        std::thread::sleep(left.min(Duration::from_millis(20)));
    }
    !STOP.load(Ordering::Acquire)
}

fn player_ready(g: &locate::Game) -> bool {
    game::player_ped(g)
        .ok()
        .and_then(game::world_position)
        .is_some_and(|p| p[0] != 0.0)
}

fn run(g: locate::Game) {
    // Bindings must be live before the menu hook/tick, otherwise F3/F4 look
    // "dead" for the whole steady-player wait (and that wait used to block tick).
    settings::load_preferences();
    *HOST_GAME.lock().unwrap_or_else(|e| e.into_inner()) = Some(g);
    log!(
        "game build {} at {:#x}; trainer menu = {} (F10 remains zlarp settings)",
        g.build.name,
        g.base,
        config::key_name(menu::KEY_OPEN.load(Ordering::Relaxed))
    );
    menu::install();
    esp::install(&g);
    // Restore world/player mods only after a short stable ped sample. Menu
    // open/nav must keep ticking the whole time — a flaky ped used to reset the
    // old 10×1s wait and leave hotkeys unresponsive for minutes.
    let mut steady = 0u32;
    let mut mods_loaded = false;
    let mut fp = false;
    while nap(Duration::from_millis(if menu::is_open() { 8 } else { 50 })) {
        // Every step is timed so a worker pass that stalls for seconds names the module that stalled it
        // (see `scriptthread::note_worker_step` and the pace line); `multiplayer` runs last and used to be
        // starved by whoever before it blocked.
        macro_rules! step {
            ($name:literal, $work:expr) => {{
                let at = std::time::Instant::now();
                $work;
                crate::scriptthread::note_worker_step($name, at.elapsed());
            }};
        }
        let worker_at = std::time::Instant::now();
        guard("worker tick", || {
            step!("menu", menu::tick(&g));
            if cpp_backend::enabled() {
                step!("multiplayer", multiplayer::tick(&g));
                return;
            }
            step!("bodyshape", bodyshape::flush());
            step!("wardrobe", wardrobe::tick(g));
            step!("wearlook", wearlook::tick(g));
            step!("failsafe", failsafe::tick(g));
            step!("swap", swap::tick(g));
            step!("inspector", inspector::tick(g));
            step!("heat", heat::tick());
            step!("world_controls", world_controls::worker(g));
            step!("autodrive", autodrive::worker(g));
            step!("vehicle_custom", vehicle_custom::worker());
            step!("vehicle_brake", vehicle_brake::tick());
            step!("vehicle_fuel", vehicle_fuel::tick());
            step!("vehicle_shop", vehicle_shop::tick());
            step!("director", director::worker());
            step!("bindings", bindings::worker(g));
            step!("bodyguards", bodyguards::worker());
            step!("car", car::poll_input());
            // While the menu is open, skip world/mod ticks so nav on the host
            // poll is not fighting worker hitch (F10 settings does the same).
            if mods_loaded && !menu::is_open() {
                step!("addons", addons::tick());
                step!("esp", esp::tick(&g));
                step!("garage", garage::tick(&g));
                step!("wanted", wanted::tick(&g));
                step!("wallet", wallet::tick(&g));
                step!("animals", animals::tick(&g));

                step!("traffic", world::traffic_tick(&g));
                step!("chaos", world::chaos_tick(&g));
                step!("player", player::tick(&g));
                step!("multiplayer", multiplayer::tick(&g));
                step!("settings", settings::save());
            }
        });
        crate::scriptthread::note_worker_pass(worker_at.elapsed());
        if !mods_loaded && !cpp_backend::enabled() {
            if player_ready(&g) {
                steady = steady.saturating_add(1);
            } else {
                steady = 0;
            }
            // ~10 × 50 ms of a live ped (0.5 s), not 10 × 1 s with full reset.
            if steady >= 10 {
                guard("load trainer mods", || {
                    settings::load(&g);
                    props::load();
                });
                mods_loaded = true;
                log!("trainer: player stable; modifications restored");
            }
        }
        let now_fp = guard("first person hotkey", || {
            mods_loaded
                && hotkey::down()
                && !menu::is_open()
                && !SETTINGS_OPEN.load(Ordering::Acquire)
                && game_focused()
        });
        if now_fp && !fp {
            toggles::toggle(toggles::FIRST_PERSON);
        }
        fp = now_fp;
    }
    guard("multiplayer ped cleanup", || multiplayer::shutdown(&g));
}

#[cfg(test)]
mod input_tests {
    use super::OpenKeyLatch;

    #[test]
    fn short_open_key_press_survives_until_the_worker_takes_it() {
        let latch = OpenKeyLatch::default();

        latch.observe(true);
        latch.observe(false);

        assert!(latch.take());
        assert!(!latch.take());
    }

    #[test]
    fn held_open_key_queues_only_one_toggle() {
        let latch = OpenKeyLatch::default();

        latch.observe(true);
        latch.observe(true);
        assert!(latch.take());
        assert!(!latch.take());

        latch.observe(false);
        latch.observe(true);
        assert!(latch.take());
    }

    #[test]
    fn settings_menu_discards_a_pending_trainer_toggle() {
        let latch = OpenKeyLatch::default();

        latch.observe(true);
        latch.reset();

        assert!(!latch.take());
    }

    #[test]
    fn reset_while_key_still_down_would_rearm_the_edge() {
        // Documents why closing the online panel must not reset ONLINE_TOGGLE:
        // take() leaves held=true; a full reset while F12 is down makes the next
        // observe() look like a fresh press (close then reopen).
        let latch = OpenKeyLatch::default();
        latch.observe(true);
        assert!(latch.take());
        latch.reset();
        latch.observe(true);
        assert!(
            latch.take(),
            "reset + still-down must rearm; callers must not reset on capture end"
        );
    }

    #[test]
    fn take_leaves_held_so_a_still_down_key_does_not_rearm() {
        let latch = OpenKeyLatch::default();
        latch.observe(true);
        assert!(latch.take());
        latch.observe(true);
        assert!(!latch.take());
        latch.observe(false);
        latch.observe(true);
        assert!(latch.take());
    }
}

/// Unfiltered host controller snapshot (XInput layout; sticks up-positive).
/// Feed panel-mouse navigation actions into the active overlay's key queue.
/// Called from the host's window-message path when panel mouse is enabled.
pub fn feed_mouse_actions(actions: &[panel_mouse::Action]) {
    menu::feed_mouse_actions(actions);
}

/// Turn optional overlay mouse control on/off and persist the choice in
/// `trainer.ini`. Used by the F10 Controls row and by the startup preference.
pub fn set_panel_mouse(on: bool) {
    panel_mouse::set_enabled(Some(on));
    settings::save();
}

/// Current state of optional overlay mouse control.
pub fn panel_mouse_enabled() -> bool {
    panel_mouse::enabled()
}

pub fn feed_controller(buttons: u16, axes: Option<[f32; 6]>) {
    input::feed(axes.map(|a| input::Pad {
        buttons,
        lt: (a[0].clamp(0., 1.) * 255.) as u8,
        rt: (a[1].clamp(0., 1.) * 255.) as u8,
        lx: (a[2].clamp(-1., 1.) * 32767.) as i16,
        ly: (a[3].clamp(-1., 1.) * 32767.) as i16,
        rx: (a[4].clamp(-1., 1.) * 32767.) as i16,
        ry: (a[5].clamp(-1., 1.) * 32767.) as i16,
    }));
}
pub fn trainer_blocks_key(vk: u8) -> bool {
    (cpp_backend::enabled() && cpp_backend::blocked_key(vk)) || (!cpp_backend::enabled() && (director::blocks_key(vk)||bindings::blocks_key(vk)))
}

pub(crate) fn host_game()->Option<locate::Game>{*HOST_GAME.lock().unwrap_or_else(|e|e.into_inner())}
