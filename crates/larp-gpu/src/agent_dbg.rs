//! Session debug NDJSON for FG on/off/on frame-rate investigation.

use std::fs::OpenOptions;
use std::io::Write;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

const PATH: &str = r"e:\Sources\gta6\larp\zlarp\.cursor\debug-962435.log";
const SESSION: &str = "962435";

static SEQ: AtomicU64 = AtomicU64::new(0);

pub(crate) fn log(hypothesis_id: &str, location: &str, message: &str, data_json: &str) {
    let ts = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis())
        .unwrap_or(0);
    let id = SEQ.fetch_add(1, Ordering::Relaxed);
    let line = format!(
        "{{\"sessionId\":\"{SESSION}\",\"id\":\"log_{ts}_{id}\",\"timestamp\":{ts},\"location\":{loc},\"message\":{msg},\"data\":{data_json},\"runId\":\"post-fix\",\"hypothesisId\":{hyp}}}\n",
        loc = json_str(location),
        msg = json_str(message),
        hyp = json_str(hypothesis_id),
    );
    if let Ok(mut f) = OpenOptions::new().create(true).append(true).open(PATH) {
        let _ = f.write_all(line.as_bytes());
    }
}

fn json_str(s: &str) -> String {
    format!("\"{}\"", s.replace('\\', "\\\\").replace('"', "\\\""))
}
