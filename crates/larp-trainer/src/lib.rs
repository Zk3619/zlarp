#![allow(dead_code)]

pub(crate) fn guard<R: Default>(what: &'static str, f: impl FnOnce() -> R) -> R {
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)).unwrap_or_else(|e| {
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

mod addons;
mod animals;
mod body;
mod build;
mod car;
mod character;
mod esp;
mod game;
mod gamethread;
mod garage;
mod hotkey;
mod jiggle;
mod lang;
mod locate;
mod locations;
mod log;
mod map_reveal;
mod mem;
mod menu;
mod mission;
mod multiplayer;
mod natives;
mod outfit;
mod people;
mod player;
mod positions;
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
mod world;

pub use multiplayer::Player as MultiplayerPlayer;

use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread::JoinHandle;
use std::time::Duration;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::GetAsyncKeyState;

pub mod config;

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
        let mods_dir = std::env::current_exe()
            .ok()
            .and_then(|p| p.parent().map(|p| p.join("mods")));
        addons::load(directory, mods_dir.as_deref());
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
            wallet::restore();
            toggles::shutdown();
            toggles::vignette_off();
            spawn::release_all();
            outfit::release_kits();
        });
        scriptthread::remove();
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

/// Queue the server-selected character model for application on the game script thread.
pub fn request_multiplayer_model(model: u64) {
    multiplayer::request_local_model(model);
}

/// Sync SixM online panel open state with host input (same role as F10's
/// `menu_open`: open ⇒ feed+block, closed ⇒ neither).
pub fn set_online_panel_open(open: bool) {
    menu::set_online_input_capture(open);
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
        guard("worker tick", || {
            menu::tick(&g);
            // While the menu is open, skip world/mod ticks so nav on the host
            // poll is not fighting worker hitch (F10 settings does the same).
            if mods_loaded && !menu::is_open() {
                addons::tick();
                esp::tick(&g);
                garage::tick(&g);
                wanted::tick(&g);
                wallet::tick(&g);
                toggles::run_tick(&g);
                animals::tick(&g);
                world::traffic_tick(&g);
                world::chaos_tick(&g);
                player::tick(&g);
                multiplayer::tick(&g);
                settings::save();
            }
        });
        if !mods_loaded {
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
