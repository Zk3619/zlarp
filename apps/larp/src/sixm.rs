//! SixM's in-game host, inside this process.
//!
//! Configure `sixm.json` next to the installation; legacy `SIXM_HOST` is used
//! only when that file is absent. Each
//! in-game tick, on the title's update thread, the host tells the client
//! where the camera is and pumps the client there: network, timers, scripts
//! and native calls all run on that thread.
//!
//! Player state comes from zlarp's actual ped entity, including cell-adjusted
//! world coordinates and its model hash. Remote player peds are rendered by
//! zlarp's own script-thread trainer integration using its curated ped list.
//!
//! Natives stay off unless `SIXM_NATIVES=1`. Even then every id is refused.
//! This host has no table of natives and will not call into the game's own
//! online services.

use serde::Deserialize;
use std::cell::RefCell;
use std::collections::{HashMap, VecDeque};
use std::panic::AssertUnwindSafe;
use std::rc::Rc;
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};

use sixm_client::{
    ClientListener, ClientOptions, ClosedBridge, DEFAULT_PORT, EntityState, HostSession,
    SessionStatus,
};

/// F9: print who is in range, without waiting for the periodic line.
const VK_F9: i32 = 0x78;

const CHAT_LIMIT: usize = 80;
const DRAFT_LIMIT: usize = 200;
const CHAT_HOLD: Duration = Duration::from_secs(5);

#[derive(Debug, Clone, PartialEq, Eq)]
struct Settings {
    host: String,
    port: u16,
    name: String,
    allow_natives: bool,
    run_scripts: bool,
    /// Virtual key that opens chat. `SIXM_CHAT_KEY`, default T.
    chat_key: u32,
}

impl Settings {
    fn from_env() -> Option<Settings> {
        let endpoint = std::env::var("SIXM_HOST").ok()?;
        let (host, port) = parse_endpoint(&endpoint)?;
        let name = std::env::var("SIXM_NAME")
            .ok()
            .filter(|name| !name.trim().is_empty())
            .or_else(|| std::env::var("USERNAME").ok())
            .filter(|name| !name.trim().is_empty())
            .unwrap_or_else(|| "Player".to_string());
        Some(Settings {
            host,
            port,
            name,
            allow_natives: flag("SIXM_NATIVES"),
            run_scripts: !matches!(
                std::env::var("SIXM_SCRIPTS").ok().as_deref().map(str::trim),
                Some("0" | "off" | "false" | "no")
            ),
            chat_key: parse_chat_key(
                std::env::var("SIXM_CHAT_KEY")
                    .ok()
                    .as_deref()
                    .unwrap_or("T"),
            ),
        })
    }
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase", default)]
struct FileSettings {
    host: String,
    name: String,
    allow_natives: bool,
    #[serde(default = "default_true")]
    run_scripts: bool,
    chat_key: String,
}

impl Default for FileSettings {
    fn default() -> Self {
        Self {
            host: String::new(),
            name: String::new(),
            allow_natives: false,
            run_scripts: true,
            chat_key: "T".into(),
        }
    }
}

fn default_true() -> bool {
    true
}

fn config_path() -> Option<std::path::PathBuf> {
    let mut candidates = Vec::new();
    if let Ok(cwd) = std::env::current_dir() {
        candidates.push(cwd.join("sixm.json"));
    }
    if let Ok(exe) = std::env::current_exe() {
        let mut dir = exe.parent()?;
        for _ in 0..3 {
            candidates.push(dir.join("sixm.json"));
            let Some(parent) = dir.parent() else { break };
            dir = parent;
        }
    }
    candidates.into_iter().find(|path| path.is_file())
}

fn from_file(path: &std::path::Path) -> Result<Option<Settings>, String> {
    if std::fs::metadata(path).map_err(|e| e.to_string())?.len() > 65536 {
        return Err("sixm.json exceeds 64 KiB".into());
    }
    let text = std::fs::read_to_string(path).map_err(|e| e.to_string())?;
    let file: FileSettings = serde_json::from_str(&text).map_err(|e| e.to_string())?;
    if file.host.trim().is_empty() {
        return Ok(None);
    }
    let (host, port) = parse_endpoint(&file.host).ok_or("Invalid server address in sixm.json")?;
    Ok(Some(Settings {
        host,
        port,
        name: if file.name.trim().is_empty() {
            "Player".into()
        } else {
            file.name
                .trim()
                .chars()
                .filter(|c| !c.is_control())
                .take(32)
                .collect()
        },
        allow_natives: file.allow_natives,
        run_scripts: file.run_scripts,
        chat_key: parse_chat_key(&file.chat_key),
    }))
}

/// Re-read the launcher's file briefly cached, so F10 or launcher edits take effect without restart.
fn settings() -> Option<Settings> {
    static SETTINGS: OnceLock<Mutex<(Instant, Option<Settings>, Option<String>)>> = OnceLock::new();
    let cache =
        SETTINGS.get_or_init(|| Mutex::new((Instant::now() - Duration::from_secs(1), None, None)));
    let mut cache = cache.lock().unwrap_or_else(|e| e.into_inner());
    if cache.0.elapsed() >= Duration::from_millis(500) {
        cache.0 = Instant::now();
        let result = match config_path() {
            Some(path) => from_file(&path),
            None => Ok(Settings::from_env()),
        };
        match result {
            Ok(settings) => {
                cache.1 = settings;
                cache.2 = None;
            }
            Err(error) => {
                if cache.2.as_ref() != Some(&error) {
                    tracing::warn!(target: "sixm", "Keeping last valid configuration: {error}");
                }
                cache.2 = Some(error);
            }
        }
    }
    cache.1.clone()
}

/// A letter, a digit, or `F1`..`F12`. Anything else is T.
fn parse_chat_key(value: &str) -> u32 {
    let upper = value.trim().to_ascii_uppercase();
    if let Some(rest) = upper.strip_prefix('F') {
        if let Ok(n) = rest.parse::<u32>() {
            if (1..=12).contains(&n) && rest.chars().all(|c| c.is_ascii_digit()) {
                return 0x70 + (n - 1);
            }
        }
    }
    if upper.len() == 1 {
        let c = upper.as_bytes()[0];
        if c.is_ascii_alphanumeric() {
            return u32::from(c);
        }
    }
    u32::from(b'T')
}

fn chat_key_label(key: u32) -> String {
    if (0x70..0x7C).contains(&key) {
        return format!("F{}", key - 0x6F);
    }
    char::from_u32(key)
        .filter(|c| c.is_ascii_alphanumeric())
        .map(|c| c.to_string())
        .unwrap_or_else(|| format!("VK {key:#x}"))
}

fn flag(name: &str) -> bool {
    matches!(
        std::env::var(name).ok().as_deref().map(str::trim),
        Some("1" | "on" | "true" | "yes")
    )
}

/// `host`, `host:port` or bracketed IPv6. A port of 0 is rejected.
fn parse_endpoint(value: &str) -> Option<(String, u16)> {
    let value = value.trim();
    if value.is_empty() {
        return None;
    }
    if let Some(rest) = value.strip_prefix('[') {
        let (host, suffix) = rest.split_once(']')?;
        if host.is_empty() {
            return None;
        }
        let port = if suffix.is_empty() {
            DEFAULT_PORT
        } else {
            suffix.strip_prefix(':')?.parse::<u16>().ok()?
        };
        return (port != 0).then(|| (host.to_string(), port));
    }
    if let Some((host, port)) = value.rsplit_once(':') {
        if host.contains(':') {
            return None;
        }
        let port = if port.is_empty() {
            return None;
        } else {
            port.parse::<u16>().ok()?
        };
        return (!host.is_empty() && port != 0).then(|| (host.to_string(), port));
    }
    Some((value.to_string(), DEFAULT_PORT))
}

/// Camera rows `(right, up, back, position)` as a local player pose.
fn pose_from_matrix(matrix: [[f32; 4]; 4]) -> Option<(f32, f32, f32, f32)> {
    let [x, y, z, _] = matrix[3];
    if ![x, y, z].into_iter().all(|n| n.is_finite()) {
        return None;
    }
    let forward_x = -matrix[2][0];
    let forward_y = -matrix[2][1];
    let heading = if forward_x == 0.0 && forward_y == 0.0 {
        0.0
    } else {
        forward_x.atan2(forward_y).to_degrees()
    };
    heading.is_finite().then_some((x, y, z, heading))
}

struct Log;

impl ClientListener for Log {
    fn print(&self, line: &str) {
        tracing::info!(target: "sixm", "{line}");
    }

    fn player_joined(&self, id: u16, name: &str) {
        tracing::info!(target: "sixm", "#{id} {name} joined");
        remember_name(name, id);
    }

    fn player_left(&self, id: u16, name: &str, reason: &str) {
        tracing::info!(target: "sixm", "#{id} {name} left ({reason})");
    }

    fn net_event(&self, name: &str, args: &[sixm_client::Json]) {
        if name != "chat:message" || args.len() < 2 {
            return;
        }
        let (Some(author), Some(text)) = (args[0].as_str(), args[1].as_str()) else {
            return;
        };
        push_chat(author, text);
    }

    fn disconnected(&self, reason: &str) {
        tracing::warn!(target: "sixm", "disconnected: {reason}");
    }
}

struct Tick {
    configuration: Settings,
    session: HostSession,
    reported: SessionStatus,
    origin: Option<(f32, f32, f32, Instant)>,
    spoke: Instant,
    f9: bool,
}

/// Once per in-game tick, after the title has simulated the frame.
/// Reads sixm.json (or legacy SIXM_HOST when no file exists). Never panics into the title.
pub fn after_game_tick() {
    if std::panic::catch_unwind(AssertUnwindSafe(tick)).is_err() {
        static ONCE: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
        if !ONCE.swap(true, std::sync::atomic::Ordering::Relaxed) {
            tracing::error!(target: "sixm", "the host panicked; it will not be pumped again this tick, and the title continues");
        }
    }
}

fn tick() {
    let settings = settings();
    TICK.with(|slot| {
        let mut tick = slot.borrow_mut();
        if tick
            .as_ref()
            .is_some_and(|tick| Some(&tick.configuration) != settings.as_ref())
        {
            *tick = None;
            larp_trainer::sync_multiplayer_players(Vec::new());
            RETRY_AT.with(|retry| retry.set(None));
        }
        if let Some(settings) = settings.as_ref() {
            if tick.is_none()
                && RETRY_AT.with(|retry| retry.get().is_none_or(|at| Instant::now() >= at))
            {
                *tick = Tick::start(settings);
                RETRY_AT.with(|retry| retry.set(Some(Instant::now() + Duration::from_secs(3))));
            }
            if let Some(active) = tick.as_mut() {
                active.step(settings);
            }
            if tick.as_ref().is_some_and(|active| {
                matches!(
                    active.session.status(),
                    SessionStatus::Failed | SessionStatus::Disconnected
                )
            }) {
                *tick = None;
                larp_trainer::sync_multiplayer_players(Vec::new());
                RETRY_AT.with(|retry| retry.set(Some(Instant::now() + Duration::from_secs(3))));
            }
        } else {
            let had_session = tick.is_some();
            *tick = None;
            if had_session {
                larp_trainer::sync_multiplayer_players(Vec::new());
            }
            RETRY_AT.with(|retry| retry.set(None));
            {
                let mut hud = lock_hud();
                end_typing(&mut hud, false);
                hud.people.clear();
                hud.names.clear();
                hud.pending_echo.clear();
                hud.outgoing.clear();
            }
            conceal_marks();
        }
    });
}

thread_local! {
    static TICK: RefCell<Option<Tick>> = const { RefCell::new(None) };
    static RETRY_AT: std::cell::Cell<Option<Instant>> = const { std::cell::Cell::new(None) };
}

impl Tick {
    fn start(settings: &Settings) -> Option<Tick> {
        tracing::info!(
            target: "sixm",
            "joining {}:{} as {} (client scripts {}, game natives refused, chat {})",
            settings.host,
            settings.port,
            settings.name,
            if settings.run_scripts { "on" } else { "off" },
            chat_key_label(settings.chat_key),
        );
        tracing::info!(
            target: "sixm",
            "another larp with a different SIXM_NAME can join, or run sixm-client --companion against this server",
        );
        register_chat_keys();
        let session = HostSession::start(
            ClientOptions {
                host: settings.host.clone(),
                port: settings.port,
                name: settings.name.clone(),
                build: format!("zlarp/sixm-host {}", sixm_client::VERSION),
                secure: false,
                state_transport: Default::default(),
                run_scripts: settings.run_scripts,
                allow_natives: settings.allow_natives,
            },
            Rc::new(Log),
            Some(Rc::new(ClosedBridge)),
        );
        match session {
            Ok(session) => Some(Tick {
                configuration: settings.clone(),
                session,
                reported: SessionStatus::Connecting,
                origin: None,
                spoke: Instant::now() - Duration::from_secs(10),
                f9: false,
            }),
            Err(reason) => {
                tracing::error!(target: "sixm", "the host did not start: {reason}");
                None
            }
        }
    }

    fn step(&mut self, settings: &Settings) {
        let view = crate::hooks::camera_view();
        let pose = view.and_then(|view| pose_from_matrix(view.matrix));
        let local = larp_trainer::multiplayer_local_player();
        self.note_names(settings);
        let network_pose = local
            .map(|player| {
                (
                    player.position[0],
                    player.position[1],
                    player.position[2],
                    player.heading,
                )
            })
            .or(pose);
        if let Some((x, y, z, heading)) = network_pose {
            let (vx, vy, vz) = match self.origin {
                Some((px, py, pz, when)) => {
                    let dt = when.elapsed().as_secs_f32();
                    if (0.001..0.5).contains(&dt) {
                        ((x - px) / dt, (y - py) / dt, (z - pz) / dt)
                    } else {
                        (0.0, 0.0, 0.0)
                    }
                }
                None => (0.0, 0.0, 0.0),
            };
            self.origin = Some((x, y, z, Instant::now()));
            let _ = self.session.set_state(EntityState {
                x,
                y,
                z,
                heading,
                vx,
                vy,
                vz,
                model: local.map_or(0, |player| player.model),
                flags: 0,
            });
        }

        let status = self.session.pump();
        let remote_players = self
            .session
            .players()
            .into_iter()
            .filter_map(|player| {
                let state = player.state?;
                Some(larp_trainer::MultiplayerPlayer {
                    id: player.id,
                    model: state.model,
                    position: [state.x, state.y, state.z],
                    heading: state.heading,
                })
            })
            .collect();
        larp_trainer::sync_multiplayer_players(remote_players);
        if status != self.reported {
            self.reported = status;
            match status {
                SessionStatus::Connected => tracing::info!(
                    target: "sixm",
                    "connected to \"{}\" as player {}",
                    self.session.server_name(),
                    self.session.id(),
                ),
                SessionStatus::Failed | SessionStatus::Disconnected => {
                    tracing::warn!(target: "sixm", "{}", self.session.last_error());
                }
                SessionStatus::Connecting => {}
            }
        }

        let pressed = f9_down();
        let edge = pressed && !self.f9;
        self.f9 = pressed;
        let due = self.spoke.elapsed() >= Duration::from_secs(5);
        if status == SessionStatus::Connected && (edge || due) {
            self.spoke = Instant::now();
            self.report(pose);
        }
        self.sync_marks(settings, view, pose);
        self.flush_chat();
    }

    fn note_names(&self, settings: &Settings) {
        let mut hud = lock_hud();
        hud.names.insert(settings.name.clone(), self.session.id());
        for player in self.session.players() {
            hud.names.insert(player.name, player.id);
        }
    }

    fn sync_marks(
        &self,
        settings: &Settings,
        view: Option<crate::hooks::CameraView>,
        pose: Option<(f32, f32, f32, f32)>,
    ) {
        let id = self.session.id();
        let players = self.session.players();
        let mut people = Vec::new();
        if let Some((x, y, z, heading)) = pose {
            people.push(crate::sixm_draw::Person {
                x,
                y,
                z,
                heading,
                name: settings.name.clone(),
                color: crate::sixm_draw::player_color(id),
                named: false,
            });
        }
        for player in players {
            let Some(state) = player.state else {
                continue;
            };
            people.push(crate::sixm_draw::Person {
                x: state.x,
                y: state.y,
                z: state.z,
                heading: state.heading,
                name: player.name,
                color: crate::sixm_draw::player_color(player.id),
                named: true,
            });
        }
        let mut hud = lock_hud();
        hud.names.insert(settings.name.clone(), id);
        hud.camera = view.map(|view| crate::sixm_draw::Cam {
            matrix: view.matrix,
            fov_degrees: view.fov_degrees,
            aspect: view.aspect,
        });
        hud.heading = pose.map(|(_, _, _, heading)| heading).unwrap_or(0.0);
        hud.people = people;
        hud.self_name = settings.name.clone();
        hud.map = larp_hle::mapmouse::map_plane();
        age_chat(&mut hud, Instant::now());
        let show = hud.open || hud.chat_shown || hud.camera.is_some();
        drop(hud);
        if show {
            show_marks();
        } else {
            conceal_marks();
        }
    }

    fn flush_chat(&self) {
        let lines = std::mem::take(&mut lock_hud().outgoing);
        for line in lines {
            let _ = self
                .session
                .emit("chat:send", vec![sixm_client::Json::String(line)]);
        }
    }

    fn report(&self, pose: Option<(f32, f32, f32, f32)>) {
        let here = match pose {
            Some((x, y, z, heading)) => {
                format!("camera {x:.1}, {y:.1}, {z:.1} heading {heading:.0}")
            }
            None => "camera not ready".to_string(),
        };
        let mut others = String::new();
        let mut count = 0;
        for player in self.session.players() {
            let Some(state) = player.state else {
                continue;
            };
            count += 1;
            let distance = pose
                .map(|(x, y, z, _)| {
                    let dx = x - state.x;
                    let dy = y - state.y;
                    let dz = z - state.z;
                    (dx * dx + dy * dy + dz * dz).sqrt()
                })
                .unwrap_or(0.0);
            others.push_str(&format!(
                "; #{} {} {:.0} m",
                player.id, player.name, distance
            ));
        }
        let ping = self.session.ping();
        tracing::info!(target: "sixm", "{here}; {count} in range{others}; ping {ping} ms");
    }
}

fn f9_down() -> bool {
    // SAFETY: a virtual-key query. The high bit is set while F9 is down.
    unsafe { windows_sys::Win32::UI::Input::KeyboardAndMouse::GetAsyncKeyState(VK_F9) < 0 }
}

struct ChatLine {
    time: String,
    name: String,
    text: String,
    color: [u8; 3],
}

struct Hud {
    open: bool,
    /// History is on screen. Typing keeps it up; a new line holds it for
    /// [`CHAT_HOLD`]; closing without sending clears it at once.
    chat_shown: bool,
    hide_at: Option<Instant>,
    draft: String,
    scroll: usize,
    suppress_char: bool,
    outgoing: Vec<String>,
    /// Lines already shown locally, waiting for the server to echo them.
    pending_echo: VecDeque<String>,
    self_name: String,
    chat: Vec<ChatLine>,
    names: HashMap<String, u16>,
    camera: Option<crate::sixm_draw::Cam>,
    heading: f32,
    people: Vec<crate::sixm_draw::Person>,
    map: Option<larp_hle::mapmouse::MapPlane>,
}

fn lock_hud() -> std::sync::MutexGuard<'static, Hud> {
    static HUD: OnceLock<Mutex<Hud>> = OnceLock::new();
    HUD.get_or_init(|| {
        Mutex::new(Hud {
            open: false,
            chat_shown: false,
            hide_at: None,
            draft: String::new(),
            scroll: 0,
            suppress_char: false,
            outgoing: Vec::new(),
            pending_echo: VecDeque::new(),
            self_name: String::new(),
            chat: Vec::new(),
            names: HashMap::new(),
            camera: None,
            heading: 0.0,
            people: Vec::new(),
            map: None,
        })
    })
    .lock()
    .unwrap_or_else(|e| e.into_inner())
}

fn remember_name(name: &str, id: u16) {
    lock_hud().names.insert(name.to_string(), id);
}

fn push_chat(author: &str, text: &str) {
    let text = text.trim();
    if text.is_empty() {
        return;
    }
    let mut hud = lock_hud();
    if hud.pending_echo.front().is_some_and(|line| line == text) && hud.self_name == author {
        hud.pending_echo.pop_front();
        hold_chat(&mut hud, Instant::now());
        drop(hud);
        show_marks();
        return;
    }
    let color = hud
        .names
        .get(author)
        .copied()
        .map(crate::sixm_draw::player_color)
        .unwrap_or([190, 190, 190]);
    hud.chat.push(ChatLine {
        time: clock(),
        name: author.to_string(),
        text: text.chars().take(DRAFT_LIMIT).collect(),
        color,
    });
    if hud.chat.len() > CHAT_LIMIT {
        let extra = hud.chat.len() - CHAT_LIMIT;
        hud.chat.drain(0..extra);
    }
    hold_chat(&mut hud, Instant::now());
    drop(hud);
    show_marks();
}

fn clock() -> String {
    let mut time = windows_sys::Win32::Foundation::SYSTEMTIME::default();
    // SAFETY: writes a SYSTEMTIME the caller owns.
    unsafe { windows_sys::Win32::System::SystemInformation::GetLocalTime(&mut time) };
    format!("{:02}:{:02}", time.wHour, time.wMinute)
}

fn register_chat_keys() {
    static ONCE: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
    if ONCE.swap(true, std::sync::atomic::Ordering::Relaxed) {
        return;
    }
    larp_hle::modules::gameinput::mouse::set_early_message_sink(on_window_message);
}

fn marks_on() -> &'static std::sync::atomic::AtomicBool {
    static ON: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
    &ON
}

fn show_marks() {
    marks_on().store(true, std::sync::atomic::Ordering::Relaxed);
    larp_gpu::overlay::show_frame(std::sync::Arc::new(paint_frame));
}

fn conceal_marks() {
    if marks_on().swap(false, std::sync::atomic::Ordering::Relaxed) {
        larp_gpu::overlay::hide_frame();
    }
}

fn hold_chat(hud: &mut Hud, now: Instant) {
    hud.chat_shown = true;
    hud.hide_at = Some(now + CHAT_HOLD);
}

fn age_chat(hud: &mut Hud, now: Instant) {
    if hud.open {
        return;
    }
    if hud.hide_at.is_some_and(|at| now >= at) {
        hud.chat_shown = false;
        hud.hide_at = None;
    }
}

fn end_typing(hud: &mut Hud, sent: bool) {
    hud.open = false;
    hud.draft.clear();
    hud.scroll = 0;
    if sent {
        hold_chat(hud, Instant::now());
    } else {
        hud.chat_shown = false;
        hud.hide_at = None;
    }
}

fn absorb_composition() {
    let Some(text) = larp_hle::modules::lifecycle::take_composed_text() else {
        return;
    };
    let mut hud = lock_hud();
    if !hud.open {
        return;
    }
    let mut changed = false;
    for c in text.chars() {
        if c.is_control() || hud.draft.chars().count() >= DRAFT_LIMIT {
            continue;
        }
        hud.draft.push(c);
        changed = true;
    }
    drop(hud);
    if changed {
        show_marks();
    }
}

fn paint_frame(width: u32, height: u32) -> Option<(u32, u32, Vec<[u8; 4]>)> {
    let hud = lock_hud();
    let visible = hud.open || hud.chat_shown;
    let scene = crate::sixm_draw::Scene {
        camera: hud.camera,
        local_heading: hud.heading,
        people: hud.people.clone(),
        chat: if visible {
            hud.chat
                .iter()
                .map(|line| crate::sixm_draw::ChatLine {
                    time: line.time.clone(),
                    name: line.name.clone(),
                    text: line.text.clone(),
                    color: line.color,
                })
                .collect()
        } else {
            Vec::new()
        },
        scroll: hud.scroll,
        draft: hud.open.then(|| hud.draft.clone()),
        map: hud.map,
        radar_present: larp_gpu::hud_layout::radar_present(),
    };
    drop(hud);
    Some((
        width,
        height,
        crate::sixm_draw::paint(&scene, width, height),
    ))
}

const WM_KEYDOWN: u32 = 0x100;
const WM_KEYUP: u32 = 0x101;
const WM_CHAR: u32 = 0x102;
const WM_MOUSEWHEEL: u32 = 0x20A;

fn on_window_message(message: u32, wparam: usize, lparam: isize) -> bool {
    absorb_composition();
    let Some(settings) = settings() else {
        return false;
    };
    let mut hud = lock_hud();
    let chat_key = settings.chat_key;
    if message == WM_KEYDOWN && wparam as u32 == chat_key {
        let repeat = lparam & (1 << 30) != 0;
        if !hud.open && !repeat {
            hud.open = true;
            hud.chat_shown = true;
            hud.hide_at = None;
            hud.draft.clear();
            hud.scroll = 0;
            hud.suppress_char = true;
            drop(hud);
            larp_hle::modules::lifecycle::allow_text_input(true);
            show_marks();
        }
        return true;
    }
    if message == WM_KEYUP && wparam as u32 == chat_key {
        return true;
    }
    if !hud.open {
        return false;
    }
    match message {
        WM_KEYDOWN => match wparam as u32 {
            0x1B => {
                end_typing(&mut hud, false);
                drop(hud);
                larp_hle::modules::lifecycle::allow_text_input(false);
                show_marks();
            }
            0x0D => {
                let line = std::mem::take(&mut hud.draft);
                let line = line.trim();
                let sent = !line.is_empty();
                if sent {
                    let owned: String = line.chars().take(DRAFT_LIMIT).collect();
                    hud.self_name = settings.name.clone();
                    hud.outgoing.push(owned.clone());
                    hud.pending_echo.push_back(owned.clone());
                    let color = hud
                        .names
                        .get(&settings.name)
                        .copied()
                        .map(crate::sixm_draw::player_color)
                        .unwrap_or([190, 190, 190]);
                    hud.chat.push(ChatLine {
                        time: clock(),
                        name: settings.name.clone(),
                        text: owned,
                        color,
                    });
                    if hud.chat.len() > CHAT_LIMIT {
                        let extra = hud.chat.len() - CHAT_LIMIT;
                        hud.chat.drain(0..extra);
                    }
                }
                end_typing(&mut hud, sent);
                drop(hud);
                larp_hle::modules::lifecycle::allow_text_input(false);
                show_marks();
            }
            0x08 => {
                hud.draft.pop();
                drop(hud);
                show_marks();
            }
            0x21 => {
                hud.scroll = hud.scroll.saturating_add(1);
                drop(hud);
                show_marks();
            }
            0x22 => {
                hud.scroll = hud.scroll.saturating_sub(1);
                drop(hud);
                show_marks();
            }
            _ => {}
        },
        WM_CHAR => {
            if hud.suppress_char {
                hud.suppress_char = false;
                return true;
            }
            if let Some(c) = char::from_u32(wparam as u32) {
                if larp_hle::modules::lifecycle::eat_committed_char(c)
                    || larp_hle::modules::lifecycle::ime_composing()
                {
                    return true;
                }
                if !c.is_control() && hud.draft.chars().count() < DRAFT_LIMIT {
                    hud.draft.push(c);
                    drop(hud);
                    show_marks();
                }
            }
        }
        WM_MOUSEWHEEL => {
            let delta = (wparam >> 16) as u16 as i16;
            if delta > 0 {
                hud.scroll = hud.scroll.saturating_add(1);
            } else if delta < 0 {
                hud.scroll = hud.scroll.saturating_sub(1);
            }
            drop(hud);
            show_marks();
        }
        WM_KEYUP => {}
        _ => return false,
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn endpoint_without_a_port_uses_the_default() {
        assert_eq!(
            parse_endpoint("192.168.1.5"),
            Some(("192.168.1.5".to_string(), DEFAULT_PORT))
        );
    }

    #[test]
    fn endpoint_keeps_an_explicit_port() {
        assert_eq!(
            parse_endpoint(" 127.0.0.1:30121 "),
            Some(("127.0.0.1".to_string(), 30121))
        );
    }

    #[test]
    fn a_zero_port_is_rejected() {
        assert_eq!(parse_endpoint("127.0.0.1:0"), None);
    }

    #[test]
    fn the_position_row_is_the_player_and_forward_is_opposite_back() {
        let mut matrix = [[0.0; 4]; 4];
        matrix[0] = [0.0, 1.0, 0.0, 0.0];
        matrix[1] = [0.0, 0.0, 1.0, 0.0];
        matrix[2] = [-1.0, 0.0, 0.0, 0.0];
        matrix[3] = [10.0, 20.0, 30.0, 1.0];
        let (x, y, z, heading) = pose_from_matrix(matrix).unwrap();
        assert_eq!((x, y, z), (10.0, 20.0, 30.0));
        assert!((heading - 90.0).abs() < 0.01, "{heading}");
    }

    #[test]
    fn the_camera_is_absent_until_the_title_is_mapped() {
        assert!(crate::hooks::camera_matrix().is_none());
        assert!(crate::hooks::camera_view().is_none());
    }

    #[test]
    fn the_chat_key_is_a_letter_or_a_function_key() {
        assert_eq!(parse_chat_key("t"), u32::from(b'T'));
        assert_eq!(parse_chat_key(" F9 "), 0x78);
        assert_eq!(parse_chat_key("nope"), u32::from(b'T'));
    }

    #[test]
    fn chat_stays_for_five_seconds_and_hides_at_once_when_closed_blank() {
        let now = Instant::now();
        let mut hud = Hud {
            open: false,
            chat_shown: false,
            hide_at: None,
            draft: String::new(),
            scroll: 0,
            suppress_char: false,
            outgoing: Vec::new(),
            pending_echo: VecDeque::new(),
            self_name: String::new(),
            chat: Vec::new(),
            names: HashMap::new(),
            camera: None,
            heading: 0.0,
            people: Vec::new(),
            map: None,
        };
        hold_chat(&mut hud, now);
        age_chat(&mut hud, now + Duration::from_secs(4));
        assert!(hud.chat_shown);
        age_chat(&mut hud, now + CHAT_HOLD);
        assert!(!hud.chat_shown);
        assert!(hud.hide_at.is_none());

        hud.open = true;
        hud.chat_shown = true;
        hud.hide_at = Some(now);
        age_chat(&mut hud, now + Duration::from_secs(9));
        assert!(hud.chat_shown, "typing keeps the history up");

        end_typing(&mut hud, false);
        assert!(!hud.open);
        assert!(!hud.chat_shown);

        end_typing(&mut hud, true);
        assert!(hud.chat_shown);
        assert!(hud.hide_at.is_some());
    }

    #[test]
    fn a_non_finite_camera_is_not_sent() {
        let mut matrix = [[0.0; 4]; 4];
        matrix[3][0] = f32::NAN;
        assert!(pose_from_matrix(matrix).is_none());
    }
}

#[cfg(test)]
mod file_config_tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    #[test]
    fn file_defaults_scripts_on_and_supports_explicit_offline_mode() {
        let path = std::env::temp_dir().join(format!(
            "sixm-settings-{}-{}.json",
            std::process::id(),
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        std::fs::write(&path, r#"{"host":"127.0.0.1:30120","name":"Test Pilot"}"#).unwrap();
        let settings = from_file(&path).unwrap().unwrap();
        assert_eq!(settings.host, "127.0.0.1");
        assert_eq!(settings.port, 30120);
        assert_eq!(settings.name, "Test Pilot");
        assert!(settings.run_scripts);
        assert!(!settings.allow_natives);
        assert_eq!(settings.chat_key, u32::from(b'T'));
        std::fs::write(&path, r#"{"host":"","runScripts":false}"#).unwrap();
        assert!(from_file(&path).unwrap().is_none());
        std::fs::write(&path, "not json").unwrap();
        assert!(from_file(&path).is_err());
        let _ = std::fs::remove_file(path);
    }

    #[test]
    fn configured_endpoint_handles_ipv4_and_bracketed_ipv6() {
        assert_eq!(
            parse_endpoint("127.0.0.1:30120").unwrap(),
            ("127.0.0.1".into(), 30120)
        );
        assert_eq!(
            parse_endpoint("[::1]:30120").unwrap(),
            ("::1".into(), 30120)
        );
        assert!(parse_endpoint("127.0.0.1:0").is_none());
        assert!(parse_endpoint("[::1]:bad").is_none());
    }
}
