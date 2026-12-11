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

/// Latest game-thread sample of the actual local ped, including its model.
pub fn multiplayer_local_player() -> Option<MultiplayerPlayer> {
    multiplayer::local_player()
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

/// F10 settings always take priority over trainer navigation and search.
pub fn set_settings_open(open: bool) {
    SETTINGS_OPEN.store(open, Ordering::Release);
    if open {
        menu::close();
    }
}

/// Consume opening/closing keys too, before the 50 ms trainer worker catches up.
/// A bounded release latch prevents a held navigation key leaking on close.
pub fn blocks_input(keys: &[u8]) -> bool {
    static RELEASE: std::sync::Mutex<Option<std::time::Instant>> = std::sync::Mutex::new(None);
    if !ACTIVE.load(Ordering::Acquire) || SETTINGS_OPEN.load(Ordering::Acquire) {
        return false;
    }
    let opening = keys
        .iter()
        .any(|&k| u16::from(k) == menu::KEY_OPEN.load(Ordering::Relaxed));
    let mut release = RELEASE.lock().unwrap_or_else(|e| e.into_inner());
    if is_open() || opening {
        *release = Some(std::time::Instant::now());
        return true;
    }
    if release.is_some_and(|at| !keys.is_empty() && at.elapsed() < Duration::from_secs(2)) {
        return true;
    }
    *release = None;
    false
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
        std::thread::sleep(Duration::from_millis(20));
    }
    !STOP.load(Ordering::Acquire)
}

fn run(g: locate::Game) {
    log!(
        "game build {} at {:#x}; trainer menu = {} (F10 remains zlarp settings)",
        g.build.name,
        g.base,
        config::key_name(menu::KEY_OPEN.load(Ordering::Relaxed))
    );
    menu::install();
    esp::install(&g);
    // Wait for a stable player before restoring modifications.
    let mut steady = 0;
    while steady < 10 {
        steady = if game::player_ped(&g)
            .ok()
            .and_then(game::world_position)
            .is_some_and(|p| p[0] != 0.0)
        {
            steady + 1
        } else {
            0
        };
        if !nap(Duration::from_secs(1)) {
            return;
        }
    }
    settings::load(&g);
    props::load();
    let mut fp = false;
    while nap(Duration::from_millis(50)) {
        guard("worker tick", || {
            menu::tick(&g);
            addons::tick();
            esp::tick(&g);
            garage::tick(&g);
            wanted::tick(&g);
            wallet::tick(&g);
            toggles::run_tick(&g);
            world::traffic_tick(&g);
            world::chaos_tick(&g);
            player::tick(&g);
            multiplayer::tick(&g);
            settings::save();
        });
        let now_fp = guard("first person hotkey", || {
            hotkey::down()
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
