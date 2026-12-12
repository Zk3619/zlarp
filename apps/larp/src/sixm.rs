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

use serde::{Deserialize, Serialize};
use std::cell::RefCell;
use std::collections::{HashMap, VecDeque};
use std::net::TcpStream;
use std::panic::AssertUnwindSafe;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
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

#[derive(Clone, PartialEq, Eq)]
struct Settings {
    host: String,
    port: u16,
    name: String,
    password: String,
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
            password: std::env::var("SIXM_PASSWORD").unwrap_or_default(),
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

#[derive(Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", default)]
struct FileSettings {
    host: String,
    name: String,
    password: String,
    server_password: String,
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
            password: String::new(),
            server_password: String::new(),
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

fn writable_config_path() -> Option<PathBuf> {
    config_path().or_else(|| {
        std::env::current_exe()
            .ok()?
            .parent()
            .map(|dir| dir.join("sixm.json"))
    })
}

fn set_config_credentials(
    host: &str,
    password: &str,
    server_password: Option<&str>,
) -> Result<(), String> {
    if password.len() > 128 || password.chars().any(char::is_control) {
        return Err(larp_core::i18n::text("sixm.online.error.invalid_password").to_owned());
    }
    let path = writable_config_path().ok_or_else(|| {
        larp_core::i18n::text("sixm.online.error.installation_directory")
    })?;
    let mut file = if path.is_file() {
        let bytes = std::fs::read(&path).map_err(|error| {
            larp_core::i18n::format("sixm.online.error.config_read", &[&error.to_string()])
        })?;
        if bytes.len() > 65536 {
            return Err(larp_core::i18n::text("sixm.online.error.config_too_large").to_owned());
        }
        serde_json::from_slice::<FileSettings>(&bytes).map_err(|error| {
            larp_core::i18n::format("sixm.online.error.config_invalid", &[&error.to_string()])
        })?
    } else {
        FileSettings::default()
    };
    file.host = host.to_string();
    file.password = password.to_string();
    if let Some(server_password) = server_password {
        if server_password.len() > 128 || server_password.chars().any(char::is_control) {
            return Err(larp_core::i18n::text("sixm.online.error.invalid_password").to_owned());
        }
        file.server_password = server_password.to_string();
    }
    let mut bytes = serde_json::to_vec_pretty(&file).map_err(|error| {
        larp_core::i18n::format("sixm.online.error.config_write", &[&error.to_string()])
    })?;
    bytes.push(b'\n');
    let temp = path.with_extension("json.tmp");
    std::fs::write(&temp, bytes).map_err(|error| {
        larp_core::i18n::format("sixm.online.error.config_write", &[&error.to_string()])
    })?;
    if path.exists() {
        std::fs::remove_file(&path).map_err(|error| {
            let _ = std::fs::remove_file(&temp);
            larp_core::i18n::format("sixm.online.error.config_write", &[&error.to_string()])
        })?;
    }
    std::fs::rename(&temp, &path).map_err(|error| {
        let _ = std::fs::remove_file(&temp);
        larp_core::i18n::format("sixm.online.error.config_write", &[&error.to_string()])
    })
}

fn write_local_server_password(server_dir: &Path, password: &str) -> Result<(), String> {
    if password.len() > 128 || password.chars().any(char::is_control) {
        return Err(larp_core::i18n::text("sixm.online.error.invalid_password").to_owned());
    }
    let path = server_dir.join("server.cfg");
    let mut config = if path.is_file() {
        std::fs::read_to_string(&path).map_err(|error| {
            larp_core::i18n::format("sixm.online.error.config_read", &[&error.to_string()])
        })?
    } else {
        String::new()
    };
    const START: &str = "# BEGIN ZLARP SIXM PASSWORD";
    const END: &str = "# END ZLARP SIXM PASSWORD";
    while let Some(start) = config.find(START) {
        let Some(end) = config[start..].find(END) else {
            return Err(larp_core::i18n::text("sixm.online.error.config_invalid_block").to_owned());
        };
        let end = start + end + END.len();
        config.replace_range(start..end, "");
    }
    let escaped = password.replace('\\', "\\\\").replace('"', "\\\"");
    config.push_str(
        "
",
    );
    config.push_str(START);
    config.push_str(
        "
sv_password \"",
    );
    config.push_str(&escaped);
    config.push_str(
        "\"
",
    );
    config.push_str(END);
    config.push_str(
        "
",
    );
    let temp = path.with_extension("cfg.tmp");
    std::fs::write(&temp, config).map_err(|error| {
        larp_core::i18n::format("sixm.online.error.config_write", &[&error.to_string()])
    })?;
    if path.exists() {
        std::fs::remove_file(&path).map_err(|error| {
            let _ = std::fs::remove_file(&temp);
            larp_core::i18n::format("sixm.online.error.config_write", &[&error.to_string()])
        })?;
    }
    std::fs::rename(&temp, &path).map_err(|error| {
        let _ = std::fs::remove_file(&temp);
        larp_core::i18n::format("sixm.online.error.config_write", &[&error.to_string()])
    })
}

fn start_local_server(server_password: &str) -> Result<(), String> {
    let root = std::env::current_exe()
        .ok()
        .and_then(|path| path.parent().map(Path::to_owned))
        .and_then(|bin| bin.parent().map(Path::to_owned))
        .ok_or_else(|| larp_core::i18n::text("sixm.online.error.installation_directory"))?;
    let server_dir = root.join("server");
    let executable = server_dir.join("sixm-server.exe");
    if !executable.is_file() {
        let executable = executable.display().to_string();
        return Err(larp_core::i18n::format(
            "sixm.online.error.local_server_missing",
            &[&executable],
        ));
    }
    let address = std::net::SocketAddr::from(([127, 0, 0, 1], DEFAULT_PORT));
    if TcpStream::connect_timeout(&address, Duration::from_millis(150)).is_ok() {
        let current_password = writable_config_path()
            .and_then(|path| std::fs::read(path).ok())
            .and_then(|bytes| serde_json::from_slice::<FileSettings>(&bytes).ok())
            .map(|file| file.server_password)
            .unwrap_or_default();
        if current_password != server_password {
            return Err(larp_core::i18n::text(
                "sixm.online.error.local_server_password_running",
            ).to_owned());
        }
        return set_config_credentials(&format!("127.0.0.1:{DEFAULT_PORT}"), server_password, None);
    }
    write_local_server_password(&server_dir, server_password)?;
    {
        use std::os::windows::process::CommandExt;
        std::process::Command::new(&executable)
            .current_dir(&server_dir)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .creation_flags(0x0800_0000)
            .spawn()
            .map_err(|error| {
                larp_core::i18n::format(
                    "sixm.online.error.start_local_server",
                    &[&error.to_string()],
                )
            })?;
    }
    set_config_credentials(
        &format!("127.0.0.1:{DEFAULT_PORT}"),
        server_password,
        Some(server_password),
    )
}

#[derive(Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
struct LocalIdentity {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    resume_key: Option<String>,
    #[serde(default, skip_serializing_if = "std::collections::BTreeMap::is_empty")]
    resume_keys: std::collections::BTreeMap<String, String>,
}

fn identity_path() -> Option<PathBuf> {
    let base = config_path()
        .and_then(|path| path.parent().map(Path::to_owned))
        .or_else(|| std::env::current_exe().ok()?.parent().map(Path::to_owned))?;
    Some(base.join("sixm-identity.json"))
}

fn server_identity_key(settings: &Settings) -> String {
    format!(
        "{}:{}",
        settings.host.trim().to_ascii_lowercase(),
        settings.port
    )
}

fn valid_resume_key(resume_key: &str) -> bool {
    resume_key.len() == 64 && resume_key.bytes().all(|byte| byte.is_ascii_hexdigit())
}

fn load_resume_key(server_key: &str) -> Option<String> {
    let path = identity_path()?;
    let metadata = std::fs::metadata(&path).ok()?;
    if metadata.len() > 65536 {
        tracing::warn!(target: "sixm", "local identity file exceeds 64 KiB; starting a new identity");
        return None;
    }
    let bytes = std::fs::read(path).ok()?;
    let identity: LocalIdentity = serde_json::from_slice(&bytes).ok()?;
    identity
        .resume_keys
        .get(server_key)
        .or(identity.resume_key.as_ref())
        .filter(|key| valid_resume_key(key))
        .cloned()
}

fn save_resume_key(server_key: &str, resume_key: &str) {
    if !valid_resume_key(resume_key) {
        return;
    }
    let Some(path) = identity_path() else { return };
    let Some(parent) = path.parent() else { return };
    if let Err(error) = std::fs::create_dir_all(parent) {
        tracing::warn!(target: "sixm", "could not create identity directory: {error}");
        return;
    }
    let mut identity = if std::fs::metadata(&path).is_ok_and(|metadata| metadata.len() <= 65536) {
        std::fs::read(&path)
            .ok()
            .and_then(|bytes| serde_json::from_slice::<LocalIdentity>(&bytes).ok())
            .unwrap_or_else(|| LocalIdentity {
                resume_key: None,
                resume_keys: std::collections::BTreeMap::new(),
            })
    } else {
        LocalIdentity {
            resume_key: None,
            resume_keys: std::collections::BTreeMap::new(),
        }
    };
    identity.resume_key = None;
    identity
        .resume_keys
        .insert(server_key.to_owned(), resume_key.to_owned());
    let temp = path.with_extension("json.tmp");
    let bytes = match serde_json::to_vec(&identity) {
        Ok(bytes) => bytes,
        Err(error) => {
            tracing::warn!(target: "sixm", "could not encode local identity: {error}");
            return;
        }
    };
    if let Err(error) = std::fs::write(&temp, bytes) {
        tracing::warn!(target: "sixm", "could not write local identity: {error}");
        return;
    }
    if path.exists() {
        if let Err(error) = std::fs::remove_file(&path) {
            tracing::warn!(target: "sixm", "could not replace local identity: {error}");
            let _ = std::fs::remove_file(temp);
            return;
        }
    }
    if let Err(error) = std::fs::rename(&temp, &path) {
        tracing::warn!(target: "sixm", "could not commit local identity: {error}");
        let _ = std::fs::remove_file(temp);
    }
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
        password: file.password,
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
    server_key: String,
    session: HostSession,
    reported: SessionStatus,
    origin: Option<(f32, f32, f32, Instant)>,
    spoke: Instant,
    f9: bool,
    applied_profile: Option<(String, u64)>,
    target_model: Option<u64>,
    first_join: bool,
    first_join_prompted: bool,
}

#[derive(Debug)]
enum PanelCommand {
    Connect(String, String),
    Disconnect,
    StartLocalServer(String),
    SelectModel(u64),
    ToggleCompanion,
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
    manage_companion_lifecycle();
    register_chat_keys();
    // Keep panel UI and host open-state in lockstep (F10-style: open == owns input).
    // Trainer open dismisses the online panel; never leave a HUD page open without
    // host capture, or capture set without a page.
    sync_online_panel_with_host();
    process_online_keys();
    process_panel_commands();
    let settings = settings();
    TICK.with(|slot| {
        let mut tick = slot.borrow_mut();
        if tick
            .as_ref()
            .is_some_and(|tick| Some(&tick.configuration) != settings.as_ref())
        {
            *tick = None;
            larp_trainer::set_multiplayer_online(false);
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
                larp_trainer::set_multiplayer_online(false);
                larp_trainer::sync_multiplayer_players(Vec::new());
                RETRY_AT.with(|retry| retry.set(Some(Instant::now() + Duration::from_secs(3))));
            }
        } else {
            let had_session = tick.is_some();
            *tick = None;
            larp_trainer::set_multiplayer_online(false);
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
            if lock_hud().online_page.is_none() {
                conceal_marks();
            }
        }
        let status = tick.as_ref().map(|active| active.session.status());
        larp_trainer::set_multiplayer_online(status == Some(SessionStatus::Connected));
        let mut hud = lock_hud();
        hud.connected = status == Some(SessionStatus::Connected);
        hud.status = match status {
            Some(SessionStatus::Connected) => {
                larp_core::i18n::text("sixm.online.status.connected").to_owned()
            }
            Some(SessionStatus::Connecting) => {
                larp_core::i18n::text("sixm.online.status.connecting").to_owned()
            }
            Some(SessionStatus::Failed) => {
                larp_core::i18n::text("sixm.online.status.connection_failed").to_owned()
            }
            Some(SessionStatus::Disconnected) => {
                larp_core::i18n::text("sixm.online.status.disconnected").to_owned()
            }
            None => larp_core::i18n::text("sixm.online.status.offline").to_owned(),
        };
    });
}

thread_local! {
    static TICK: RefCell<Option<Tick>> = const { RefCell::new(None) };
    static RETRY_AT: std::cell::Cell<Option<Instant>> = const { std::cell::Cell::new(None) };
    static PENDING_MODEL_SELECTION: std::cell::Cell<Option<u64>> = const { std::cell::Cell::new(None) };
}

impl Tick {
    fn start(settings: &Settings) -> Option<Tick> {
        let server_key = server_identity_key(settings);
        let resume_key = load_resume_key(&server_key);
        let first_join = resume_key.is_none();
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
                password: (!settings.password.is_empty()).then(|| settings.password.clone()),
                resume_key,
            },
            Rc::new(Log),
            Some(Rc::new(ClosedBridge)),
        );
        match session {
            Ok(session) => Some(Tick {
                configuration: settings.clone(),
                server_key,
                session,
                reported: SessionStatus::Connecting,
                origin: None,
                spoke: Instant::now() - Duration::from_secs(10),
                f9: false,
                applied_profile: None,
                target_model: None,
                first_join,
                first_join_prompted: false,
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
        let status = self.session.pump();
        if let Some(profile) = self.session.profile() {
            save_resume_key(&self.server_key, &profile.resume_key);
            let identity = (profile.player_uuid.clone(), profile.model);
            if self.applied_profile.as_ref() != Some(&identity) {
                self.target_model = Some(profile.model);
                larp_trainer::request_multiplayer_model(profile.model);
                self.applied_profile = Some(identity);
            }
            if self.first_join && !self.first_join_prompted {
                self.first_join_prompted = true;
                // Status only — no overlay and no auto-open panel (both fought F10-style
                // trainer input after join).
                lock_hud().status =
                    larp_core::i18n::text("sixm.online.status.choose_character").to_owned();
            }
        }
        if let Some(model) = PENDING_MODEL_SELECTION.with(std::cell::Cell::take) {
            self.target_model = Some(model);
        }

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
        // Do not publish the pre-join model. The server's profile model (or a
        // newly selected model) must be live locally before state can replace it.
        if let (Some(target_model), Some(local), Some((x, y, z, heading))) =
            (self.target_model, local, network_pose)
            && local.model == target_model
        {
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
                model: local.model,
                flags: local.flags,
                vehicle_model: 0,
                vehicle_owner: 0,
                vehicle_seat: 0,
            });
        }

        let remote_players = self
            .session
            .players()
            .into_iter()
            .filter_map(|player| {
                let state = self.session.smoothed_state(player.id).or(player.state)?;
                Some(larp_trainer::MultiplayerPlayer {
                    id: player.id,
                    model: state.model,
                    position: [state.x, state.y, state.z],
                    heading: state.heading,
                    velocity: [state.vx, state.vy, state.vz],
                    flags: state.flags,
                    received_at: Instant::now(),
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
        // Never key the overlay off `camera.is_some()` — the title always has a
        // camera in-game, which left a full-frame painter running every present
        // after join and starved the trainer (hitches + unstable F3/F4).
        let show = hud.open
            || hud.chat_shown
            || hud.online_page.is_some()
            || hud.people.iter().any(|person| person.named);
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
    online_page: Option<usize>,
    online_selected: usize,
    /// Character page drill-down: `None` = category list; `Some("__favorites__")` or a catalog category.
    model_category: Option<String>,
    endpoint: String,
    join_password: String,
    server_password: String,
    connected: bool,
    status: String,
    commands: VecDeque<PanelCommand>,
    companion: Option<Child>,
    companion_endpoint: Option<String>,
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
            online_page: None,
            online_selected: 0,
            model_category: None,
            endpoint: String::new(),
            join_password: String::new(),
            server_password: String::new(),
            connected: false,
            status: larp_core::i18n::text("sixm.online.status.offline").to_owned(),
            commands: VecDeque::new(),
            companion: None,
            companion_endpoint: None,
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
    if let Some(page) = hud.online_page {
        let target = match (page, hud.online_selected) {
            (1, 1) => Some(&mut hud.join_password),
            (2, 0) => Some(&mut hud.server_password),
            _ => None,
        };
        if let Some(target) = target {
            let mut changed = false;
            for c in text.chars() {
                if !c.is_control() && target.len() + c.len_utf8() <= 128 {
                    target.push(c);
                    changed = true;
                }
            }
            drop(hud);
            if changed {
                show_marks();
            }
            return;
        }
    }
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

fn resolve_model_name(model: u64) -> String {
    if let Some((name, _)) = larp_trainer::multiplayer_model_options()
        .iter()
        .find(|(_, hash)| *hash == model)
    {
        return (*name).to_string();
    }
    for (_, models) in larp_trainer::multiplayer_model_catalog() {
        if let Some((name, _)) = models.iter().find(|(_, hash)| *hash == model) {
            return name.clone();
        }
    }
    "Random / server profile".into()
}

fn paint_frame(width: u32, height: u32) -> Option<(u32, u32, Vec<[u8; 4]>)> {
    let hud = lock_hud();
    let visible = hud.open || hud.chat_shown;
    let model_name = larp_trainer::multiplayer_local_player()
        .map(|player| resolve_model_name(player.model))
        .unwrap_or_else(|| "Random / server profile".into());
    let character_models = character_row_labels(hud.model_category.as_deref());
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
        online_panel: hud.online_page.map(|page| crate::sixm_draw::OnlinePanel {
            page,
            selected: hud.online_selected,
            endpoint: hud.endpoint.clone(),
            join_password: hud.join_password.clone(),
            server_password: hud.server_password.clone(),
            status: hud.status.clone(),
            connected: hud.connected,
            companion_running: hud.companion.is_some(),
            model_name,
            models: character_models,
        }),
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
const WM_SYSKEYDOWN: u32 = 0x104;
const WM_SYSKEYUP: u32 = 0x105;
const WM_MOUSEWHEEL: u32 = 0x20A;
const VK_UP: u32 = 0x26;
const VK_DOWN: u32 = 0x28;
const VK_LEFT: u32 = 0x25;
const VK_RIGHT: u32 = 0x27;
const VK_RETURN: u32 = 0x0D;
const VK_ESCAPE: u32 = 0x1B;
const VK_BACK: u32 = 0x08;

fn is_key_message(message: u32) -> bool {
    matches!(
        message,
        WM_KEYDOWN | WM_KEYUP | WM_CHAR | WM_SYSKEYDOWN | WM_SYSKEYUP | WM_MOUSEWHEEL
    )
}

fn online_character(vk: u16, shift: bool) -> Option<char> {
    match vk {
        0x20 => Some(' '),
        0x30..=0x39 if shift => {
            Some([')', '!', '@', '#', '$', '%', '^', '&', '*', '('][usize::from(vk - 0x30)])
        }
        0x30..=0x39 => char::from_u32(u32::from(vk)),
        0x41..=0x5a => char::from_u32(u32::from(vk)).map(|character| {
            if shift {
                character
            } else {
                character.to_ascii_lowercase()
            }
        }),
        0x60..=0x69 => char::from_u32(u32::from(vk - 0x30)),
        0xba if shift => Some(':'),
        0xba => Some(';'),
        0xbb if shift => Some('+'),
        0xbb => Some('='),
        0xbc if shift => Some('<'),
        0xbc => Some(','),
        0xbf if shift => Some('?'),
        0xbf => Some('/'),
        0xc0 if shift => Some('~'),
        0xc0 => Some('`'),
        0xdc if shift => Some('|'),
        0xdc => Some('\\'),
        0xde if shift => Some('"'),
        0xde => Some('\''),
        0xbd if shift => Some('_'),
        0xbd => Some('-'),
        0xbe if shift => Some('>'),
        0xbe => Some('.'),
        0xdb if shift => Some('{'),
        0xdb => Some('['),
        0xdd if shift => Some('}'),
        0xdd => Some(']'),
        _ => None,
    }
}

/// Keep `online_page` and host `online_panel_open` identical (F10 menu_open model).
fn sync_online_panel_with_host() {
    if larp_trainer::is_open() {
        let mut hud = lock_hud();
        if hud.online_page.is_some() {
            hud.online_page = None;
            hud.model_category = None;
            let keep = hud.open || hud.chat_shown;
            drop(hud);
            larp_trainer::set_online_panel_open(false);
            if !keep {
                conceal_marks();
            }
            return;
        }
        drop(hud);
    }
    let page_open = lock_hud().online_page.is_some();
    if page_open != larp_trainer::online_panel_open() {
        larp_trainer::set_online_panel_open(page_open);
    }
}

/// F12 edge from host `gameinput` / `blocks_input` (same latch path as F10).
fn toggle_online_panel() {
    stop_companion();
    let opening = lock_hud().online_page.is_none();
    if opening {
        // Opening online dismisses the trainer — same exclusivity as F10 vs trainer.
        larp_trainer::close_menu();
    }
    let mut hud = lock_hud();
    if hud.online_page.is_some() {
        hud.online_page = None;
        hud.model_category = None;
    } else {
        let configured = settings().map(|settings| format!("{}:{}", settings.host, settings.port));
        if let Some(endpoint) = configured {
            hud.endpoint = endpoint;
        }
        if let Some(configured) = settings() {
            hud.join_password = configured.password;
            if let Some(path) = config_path() {
                if let Ok(contents) = std::fs::read_to_string(path) {
                    if let Ok(file) = serde_json::from_str::<FileSettings>(&contents) {
                        hud.server_password = file.server_password;
                    }
                }
            }
        }
        hud.online_selected = 0;
        hud.model_category = None;
        hud.online_page = Some(0);
    }
    let panel_open = hud.online_page.is_some();
    let other_overlay = hud.open || hud.chat_shown;
    drop(hud);
    larp_trainer::set_online_panel_open(panel_open);
    if panel_open || other_overlay {
        show_marks();
    } else {
        conceal_marks();
    }
}

fn process_online_keys() {
    if larp_trainer::take_online_toggle() {
        toggle_online_panel();
    }
    while let Some((vk, shift)) = larp_trainer::take_online_key() {
        if lock_hud().online_page.is_none() {
            break;
        }
        apply_online_key(WM_KEYDOWN, usize::from(vk));
        if let Some(character) = online_character(vk, shift) {
            apply_online_key(WM_CHAR, character as usize);
        }
    }
}

/// Apply one host-fed key to the online panel. Window-message sinks must not
/// call this — they only swallow, otherwise each key runs twice.
fn apply_online_key(message: u32, wparam: usize) {
    let mut hud = lock_hud();
    let Some(page) = hud.online_page else {
        return;
    };
    match message {
        WM_KEYDOWN => match wparam as u32 {
            VK_ESCAPE => {
                if page == 3 && hud.model_category.take().is_some() {
                    hud.online_selected = 0;
                } else {
                    hud.online_page = None;
                    hud.model_category = None;
                }
            }
            VK_UP => hud.online_selected = hud.online_selected.saturating_sub(1),
            VK_DOWN => {
                let count = panel_row_count(page, hud.connected, hud.model_category.as_deref());
                hud.online_selected = (hud.online_selected + 1).min(count.saturating_sub(1));
            }
            VK_LEFT => {
                hud.online_page = Some((page + 3) % 4);
                hud.online_selected = 0;
                hud.model_category = None;
            }
            VK_RIGHT => {
                hud.online_page = Some((page + 1) % 4);
                hud.online_selected = 0;
                hud.model_category = None;
            }
            VK_BACK if page == 1 && hud.online_selected == 0 => {
                hud.endpoint.pop();
            }
            VK_BACK if page == 1 && hud.online_selected == 1 => {
                hud.join_password.pop();
            }
            VK_BACK if page == 2 && hud.online_selected == 0 => {
                hud.server_password.pop();
            }
            VK_BACK if page == 3 => {
                if hud.model_category.take().is_none() {
                    hud.online_page = Some(0);
                }
                hud.online_selected = 0;
            }
            VK_BACK => {}
            VK_RETURN => panel_enter(&mut hud),
            _ => {}
        },
        WM_CHAR
            if (page == 1 && hud.online_selected == 0)
                || (page == 1 && hud.online_selected == 1)
                || (page == 2 && hud.online_selected == 0) =>
        {
            if let Some(c) = char::from_u32(wparam as u32) {
                let editing_endpoint = page == 1 && hud.online_selected == 0;
                if c.is_ascii_graphic() || (!editing_endpoint && c == ' ') {
                    if editing_endpoint {
                        if c.is_ascii_alphanumeric() || matches!(c, '.' | ':' | '[' | ']' | '-') {
                            if hud.endpoint.len() < 128 {
                                hud.endpoint.push(c);
                            }
                        }
                    } else if c.is_ascii() {
                        let target = if page == 1 {
                            &mut hud.join_password
                        } else {
                            &mut hud.server_password
                        };
                        if target.len() < 128 {
                            target.push(c);
                        }
                    }
                }
            }
        }
        _ => {}
    }
    let panel_open = hud.online_page.is_some();
    drop(hud);
    larp_trainer::set_online_panel_open(panel_open);
    if panel_open {
        show_marks();
    } else {
        let keep = {
            let hud = lock_hud();
            hud.open || hud.chat_shown
        };
        if keep {
            show_marks();
        } else {
            conceal_marks();
        }
    }
}

const FAVORITES_CATEGORY: &str = "__favorites__";

enum CharacterRow {
    Folder(String),
    Model(String, u64),
    Back,
}

fn character_rows(category: Option<&str>) -> Vec<CharacterRow> {
    match category {
        None => {
            let mut rows = vec![CharacterRow::Folder(FAVORITES_CATEGORY.into())];
            for (name, _) in larp_trainer::multiplayer_model_catalog() {
                rows.push(CharacterRow::Folder(name.clone()));
            }
            rows.push(CharacterRow::Back);
            rows
        }
        Some(FAVORITES_CATEGORY) => {
            let mut rows: Vec<CharacterRow> = larp_trainer::multiplayer_model_options()
                .iter()
                .map(|(name, model)| CharacterRow::Model((*name).into(), *model))
                .collect();
            rows.push(CharacterRow::Back);
            rows
        }
        Some(name) => {
            let mut rows: Vec<CharacterRow> = larp_trainer::multiplayer_model_catalog()
                .iter()
                .find(|(category, _)| category == name)
                .map(|(_, models)| {
                    models
                        .iter()
                        .map(|(display, model)| CharacterRow::Model(display.clone(), *model))
                        .collect()
                })
                .unwrap_or_default();
            rows.push(CharacterRow::Back);
            rows
        }
    }
}

/// Same folder mark and catalogue wording as the trainer F4 menu.
fn online_catalog_label(category: &str) -> String {
    larp_trainer::multiplayer_catalog_label(category)
}

fn character_row_labels(category: Option<&str>) -> Vec<String> {
    let catalog = larp_trainer::multiplayer_model_catalog();
    character_rows(category)
        .into_iter()
        .map(|row| match row {
            CharacterRow::Folder(id) if id == FAVORITES_CATEGORY => {
                format!("{}  \u{25b8}", larp_core::i18n::text("trainer.quick_pick"))
            }
            CharacterRow::Folder(name) => {
                let count = catalog
                    .iter()
                    .find(|(category, _)| category == &name)
                    .map(|(_, models)| models.len())
                    .unwrap_or(0);
                format!("{}  \u{25b8}  ({count})", online_catalog_label(&name))
            }
            CharacterRow::Model(name, _) => name,
            CharacterRow::Back => larp_core::i18n::text("sixm.online.back").into(),
        })
        .collect()
}

fn panel_row_count(page: usize, connected: bool, category: Option<&str>) -> usize {
    match page {
        0 => 6,
        1 => 5,
        2 => 3,
        _ => character_rows(category).len() + usize::from(!connected),
    }
}

fn panel_enter(hud: &mut Hud) {
    let previous_page = hud.online_page.unwrap_or(0);
    let previous_category = hud.model_category.clone();
    match hud.online_page.unwrap_or(0) {
        0 => match hud.online_selected {
            1 => hud.online_page = Some(1),
            2 => hud.online_page = Some(2),
            5 => {
                hud.model_category = None;
                hud.online_page = Some(3);
            }
            4 => hud.commands.push_back(PanelCommand::ToggleCompanion),
            _ => {}
        },
        1 => match hud.online_selected {
            2 => hud.commands.push_back(PanelCommand::Connect(
                hud.endpoint.trim().to_string(),
                hud.join_password.clone(),
            )),
            3 => hud.commands.push_back(PanelCommand::Disconnect),
            4 => hud.online_page = Some(0),
            _ => {}
        },
        2 => match hud.online_selected {
            1 => hud
                .commands
                .push_back(PanelCommand::StartLocalServer(hud.server_password.clone())),
            2 => hud.online_page = Some(0),
            _ => {}
        },
        _ => {
            let warn = usize::from(!hud.connected);
            let selected = hud.online_selected.saturating_sub(warn);
            if !hud.connected && hud.online_selected == 0 {
                // banner only
            } else {
                match character_rows(hud.model_category.as_deref()).get(selected) {
                    Some(CharacterRow::Folder(category)) => {
                        hud.model_category = Some(category.clone());
                        hud.online_selected = 0;
                    }
                    Some(CharacterRow::Model(_, model)) if hud.connected => {
                        hud.commands.push_back(PanelCommand::SelectModel(*model));
                    }
                    Some(CharacterRow::Back) => {
                        if hud.model_category.take().is_none() {
                            hud.online_page = Some(0);
                        }
                        hud.online_selected = 0;
                    }
                    _ => {}
                }
            }
        }
    }
    if hud.online_page.unwrap_or(0) != previous_page {
        hud.online_selected = 0;
        if hud.online_page != Some(3) {
            hud.model_category = None;
        }
    } else if hud.model_category != previous_category {
        hud.online_selected = 0;
    }
    hud.online_selected = hud.online_selected.min(
        panel_row_count(
            hud.online_page.unwrap_or(0),
            hud.connected,
            hud.model_category.as_deref(),
        )
        .saturating_sub(1),
    );
}

fn companion_executable_from(
    current_exe: Option<&Path>,
    current_dir: Option<&Path>,
    path: Option<&std::ffi::OsStr>,
) -> Result<PathBuf, String> {
    let executable_name = if cfg!(windows) {
        "sixm-client.exe"
    } else {
        "sixm-client"
    };
    let mut candidates = Vec::new();
    if let Some(explicit) = std::env::var_os("SIXM_CLIENT_EXE") {
        candidates.push(PathBuf::from(explicit));
    }
    if let Some(bin_dir) = current_exe.and_then(Path::parent) {
        // Release archives may keep companion binaries beside the host or in
        // the sibling server directory. Cargo puts binaries beside each other.
        candidates.push(bin_dir.join(executable_name));
        candidates.push(bin_dir.join("server").join(executable_name));
        if bin_dir.file_name().is_some_and(|name| name == "bin") {
            if let Some(root) = bin_dir.parent() {
                candidates.push(root.join(executable_name));
                candidates.push(root.join("server").join(executable_name));
            }
        }
    }
    if let Some(dir) = current_dir {
        candidates.push(dir.join(executable_name));
    }
    if let Some(path) = path {
        candidates.extend(std::env::split_paths(path).map(|dir| dir.join(executable_name)));
    }
    candidates
        .into_iter()
        .find(|candidate| candidate.is_file())
        .ok_or_else(|| format!("could not find {executable_name}; set SIXM_CLIENT_EXE or place it beside the host, in the current directory, or on PATH"))
}

fn companion_executable() -> Result<PathBuf, String> {
    let current_exe = std::env::current_exe().ok();
    let current_dir = std::env::current_dir().ok();
    let path = std::env::var_os("PATH");
    companion_executable_from(
        current_exe.as_deref(),
        current_dir.as_deref(),
        path.as_deref(),
    )
    .map_err(|_| larp_core::i18n::text("sixm.online.error.companion_missing").to_owned())
}

fn toggle_companion() -> Result<(), String> {
    let mut hud = lock_hud();
    if let Some(mut child) = hud.companion.take() {
        let _ = child.kill();
        let _ = child.wait();
        hud.companion_endpoint = None;
        return Ok(());
    }
    if !hud.connected {
        return Err(larp_core::i18n::text(
            "sixm.online.error.connect_before_test_player",
        ).to_owned());
    }
    let endpoint = hud.endpoint.trim().to_string();
    let (host, port) = parse_endpoint(&endpoint).ok_or_else(|| {
        larp_core::i18n::text("sixm.online.error.invalid_endpoint")
    })?;
    let password = hud.join_password.clone();
    drop(hud);
    let mut command = Command::new(companion_executable()?);
    command
        .args([
            "--host",
            &host,
            "--port",
            &port.to_string(),
            "--name",
            "zlarp-test",
            "--companion",
            "1",
            "--stay",
        ])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    if !password.is_empty() {
        command.arg("--password").arg(password);
    }
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        command.creation_flags(0x0800_0000);
    }
    let child = command
        .spawn()
        .map_err(|error| {
            larp_core::i18n::format(
                "sixm.online.error.start_test_player",
                &[&error.to_string()],
            )
        })?;
    let mut hud = lock_hud();
    hud.companion = Some(child);
    hud.companion_endpoint = Some(endpoint);
    Ok(())
}

fn stop_companion() {
    let child = lock_hud().companion.take();
    if let Some(mut child) = child {
        let _ = child.kill();
        let _ = child.wait();
    }
    lock_hud().companion_endpoint = None;
}

fn normalized_endpoint(value: &str) -> Option<(String, u16)> {
    let (host, port) = parse_endpoint(value)?;
    Some((host.trim_matches(['[', ']']).to_ascii_lowercase(), port))
}

fn manage_companion_lifecycle() {
    let (should_stop, exited) = {
        let mut hud = lock_hud();
        let expected = hud
            .companion_endpoint
            .as_deref()
            .and_then(normalized_endpoint);
        let current = normalized_endpoint(hud.endpoint.trim());
        let child_exited = hud
            .companion
            .as_mut()
            .is_some_and(|child| child.try_wait().ok().flatten().is_some());
        let should_stop =
            hud.companion.is_some() && (child_exited || !hud.connected || current != expected);
        let child = should_stop.then(|| hud.companion.take()).flatten();
        if should_stop {
            hud.companion_endpoint = None;
        }
        (child, child_exited)
    };
    if let Some(mut child) = should_stop {
        if !exited {
            let _ = child.kill();
        }
        let _ = child.wait();
    }
    if exited {
        lock_hud().status = larp_core::i18n::text("sixm.online.status.test_player_exited").to_owned();
    }
}
fn process_panel_commands() {
    let commands = std::mem::take(&mut lock_hud().commands);
    for command in commands {
        let result = match command {
            PanelCommand::Connect(endpoint, password) => {
                stop_companion();
                if parse_endpoint(&endpoint).is_none() {
                    Err(larp_core::i18n::text("sixm.online.error.invalid_endpoint").to_owned())
                } else {
                    set_config_credentials(&endpoint, &password, None)
                }
            }
            PanelCommand::Disconnect => {
                stop_companion();
                set_config_credentials("", "", None)
            }
            PanelCommand::StartLocalServer(password) => start_local_server(&password).map(|()| ()),
            PanelCommand::ToggleCompanion => toggle_companion(),
            PanelCommand::SelectModel(model) => {
                if lock_hud().connected {
                    larp_trainer::request_multiplayer_model(model);
                    PENDING_MODEL_SELECTION.with(|pending| pending.set(Some(model)));
                    Ok(())
                } else {
        Err(larp_core::i18n::text(
            "sixm.online.error.connect_before_character",
        )
        .to_owned())
                }
            }
        };
        let mut hud = lock_hud();
        hud.status = match result {
            Ok(()) => match settings() {
                Some(settings) => larp_core::i18n::format(
                    "sixm.online.status.connecting_to",
                    &[&settings.host, &settings.port],
                ),
                None => larp_core::i18n::text("sixm.online.status.disconnected").to_owned(),
            },
            Err(error) => error,
        };
    }
}

fn on_window_message(message: u32, wparam: usize, lparam: isize) -> bool {
    absorb_composition();
    // Online panel: swallow nav only (host poll applies keys). Never swallow
    // F10 / trainer open+act / F12 — those toggles must stay reachable like F10.
    if larp_trainer::online_panel_open() {
        if matches!(message, WM_KEYDOWN | WM_SYSKEYDOWN | WM_KEYUP | WM_SYSKEYUP)
            && larp_trainer::is_host_overlay_toggle(wparam as u8)
        {
            return false;
        }
        return is_key_message(message);
    }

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
    fn companion_discovery_checks_host_sibling_cwd_and_path_without_assuming_server_layout() {
        let root = std::env::temp_dir().join(format!("sixm-companion-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let host_bin = root.join("host-bin");
        let sibling_bin = root.join("release");
        let cwd = root.join("working");
        let path_dir = root.join("path");
        let configured_dir = root.join("configured");
        let cargo_root = root.join("zlarp");
        let sixm_debug = root.join("SixM").join("target").join("debug");
        std::fs::create_dir_all(&cargo_root).unwrap();
        std::fs::create_dir_all(&sixm_debug).unwrap();
        let cargo_companion = sixm_debug.join(if cfg!(windows) {
            "sixm-client.exe"
        } else {
            "sixm-client"
        });
        std::fs::write(&cargo_companion, []).unwrap();
        for dir in [&host_bin, &sibling_bin, &cwd, &path_dir, &configured_dir] {
            std::fs::create_dir_all(dir).unwrap();
        }
        let host = host_bin.join("larp.exe");
        let sibling_client = sibling_bin.join(if cfg!(windows) {
            "sixm-client.exe"
        } else {
            "sixm-client"
        });
        let cwd_client = cwd.join(if cfg!(windows) {
            "sixm-client.exe"
        } else {
            "sixm-client"
        });
        let configured_client = configured_dir.join(if cfg!(windows) {
            "sixm-client.exe"
        } else {
            "sixm-client"
        });
        let path_client = path_dir.join(if cfg!(windows) {
            "sixm-client.exe"
        } else {
            "sixm-client"
        });
        for file in [
            &host,
            &sibling_client,
            &cwd_client,
            &configured_client,
            &path_client,
        ] {
            std::fs::write(file, []).unwrap();
        }
        assert_eq!(
            companion_executable_from(Some(&host), Some(&configured_dir), None).unwrap(),
            configured_client
        );
        assert_eq!(
            companion_executable_from(Some(&host), Some(&cwd), None).unwrap(),
            cwd_client
        );
        std::fs::remove_file(&cwd_client).unwrap();
        assert_eq!(
            companion_executable_from(Some(&host), Some(&cargo_root), None).unwrap(),
            cargo_companion
        );
        std::fs::remove_file(&cargo_companion).unwrap();
        std::fs::remove_file(&sibling_client).unwrap();
        assert_eq!(
            companion_executable_from(Some(&host), Some(&cwd), None).unwrap(),
            sibling_client
        );
        std::fs::remove_file(&sibling_client).unwrap();
        assert_eq!(
            companion_executable_from(Some(&host), Some(&cwd), None).unwrap(),
            cwd_client
        );
        std::fs::remove_file(&cwd_client).unwrap();
        assert_eq!(
            companion_executable_from(Some(&host), None, Some(path_dir.as_os_str())).unwrap(),
            path_client
        );
        std::fs::remove_dir_all(root).unwrap();
    }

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
    fn endpoint_comparison_ignores_host_case_and_ipv6_brackets() {
        assert_eq!(
            normalized_endpoint("EXAMPLE.com:30120"),
            normalized_endpoint("example.COM:30120")
        );
        assert_eq!(
            normalized_endpoint("[::1]:30120"),
            normalized_endpoint("::1:30120")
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
            online_page: None,
            online_selected: 0,
            model_category: None,
            endpoint: String::new(),
            join_password: String::new(),
            server_password: String::new(),
            connected: false,
            status: String::new(),
            commands: VecDeque::new(),
            companion: None,
            companion_endpoint: None,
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
