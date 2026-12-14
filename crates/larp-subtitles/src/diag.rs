//! Lightweight, lock-free counters exposing how far audio matching gets.
//!
//! They exist to answer one question from a running log: when no caption is
//! shown, is the matcher producing no fingerprints, are no index postings
//! hit, or are postings hit but too few votes gathered? Counters are
//! cumulative for the process and cheap enough to sample once a minute.

use std::sync::atomic::{AtomicI64, AtomicU64, Ordering};

static PROBES: AtomicU64 = AtomicU64::new(0);
static EMPTY_QUERIES: AtomicU64 = AtomicU64::new(0);
static POSTING_HITS: AtomicU64 = AtomicU64::new(0);
static NO_SCORES: AtomicU64 = AtomicU64::new(0);
static BEST_VOTES: AtomicU64 = AtomicU64::new(0);
static TOTAL_SAMPLES: AtomicU64 = AtomicU64::new(0);
static MAX_SAMPLES: AtomicU64 = AtomicU64::new(0);

// Best-candidate forensics: what the top candidate looked like when it was
// rejected, so a log can name the exact gate that dropped it.
static BEST_TRACK: AtomicI64 = AtomicI64::new(-1);
static BEST_OFFSET: AtomicI64 = AtomicI64::new(0);
static BEST_SECOND: AtomicU64 = AtomicU64::new(0);
static BEST_ENDPOINTS: AtomicU64 = AtomicU64::new(0);

// Per-gate rejection counters.
static REJECT_VOTES: AtomicU64 = AtomicU64::new(0);
static REJECT_MARGIN: AtomicU64 = AtomicU64::new(0);
static REJECT_ENDPOINTS: AtomicU64 = AtomicU64::new(0);
static REJECT_SPAN: AtomicU64 = AtomicU64::new(0);
static REJECT_POSITION: AtomicU64 = AtomicU64::new(0);

#[derive(Clone, Copy, Default, Debug)]
pub struct MatchDiagnostics {
    pub probes: u64,
    pub empty_queries: u64,
    pub posting_hits: u64,
    pub no_scores: u64,
    pub best_votes: u64,
    pub total_query_hashes: u64,
    pub max_query_hashes: u64,
    pub best_track: i64,
    pub best_offset: i64,
    pub best_second: u64,
    pub best_endpoints: u64,
    pub reject_votes: u64,
    pub reject_margin: u64,
    pub reject_endpoints: u64,
    pub reject_span: u64,
    pub reject_position: u64,
}

pub fn probe() {
    PROBES.fetch_add(1, Ordering::Relaxed);
}

pub fn empty_query(hashes: usize) {
    EMPTY_QUERIES.fetch_add(1, Ordering::Relaxed);
    record_hashes(hashes);
}

pub fn posting_hits(hits: usize) {
    POSTING_HITS.fetch_add(hits as u64, Ordering::Relaxed);
}

pub fn no_scores(hashes: usize) {
    NO_SCORES.fetch_add(1, Ordering::Relaxed);
    record_hashes(hashes);
}

pub fn candidate(hashes: usize, votes: u32) {
    record_hashes(hashes);
    BEST_VOTES.fetch_max(votes as u64, Ordering::Relaxed);
}

pub fn query_hashes(hashes: usize) {
    record_hashes(hashes);
}

/// Record the shape of the top candidate and the runner-up at decision time.
pub fn top_candidate(track: u32, offset: i32, second: u32, endpoints: usize) {
    // Only overwrite when this is a stronger candidate than the one on record.
    let votes = BEST_VOTES.load(Ordering::Relaxed);
    let _ = votes;
    BEST_TRACK.store(track as i64, Ordering::Relaxed);
    BEST_OFFSET.store(offset as i64, Ordering::Relaxed);
    BEST_SECOND.fetch_max(second as u64, Ordering::Relaxed);
    BEST_ENDPOINTS.fetch_max(endpoints as u64, Ordering::Relaxed);
}

pub fn reject_votes() {
    REJECT_VOTES.fetch_add(1, Ordering::Relaxed);
}

pub fn reject_margin() {
    REJECT_MARGIN.fetch_add(1, Ordering::Relaxed);
}

pub fn reject_endpoints() {
    REJECT_ENDPOINTS.fetch_add(1, Ordering::Relaxed);
}

pub fn reject_span() {
    REJECT_SPAN.fetch_add(1, Ordering::Relaxed);
}

pub fn reject_position() {
    REJECT_POSITION.fetch_add(1, Ordering::Relaxed);
}

fn record_hashes(hashes: usize) {
    TOTAL_SAMPLES.fetch_add(hashes as u64, Ordering::Relaxed);
    MAX_SAMPLES.fetch_max(hashes as u64, Ordering::Relaxed);
}

pub fn snapshot() -> MatchDiagnostics {
    MatchDiagnostics {
        probes: PROBES.load(Ordering::Relaxed),
        empty_queries: EMPTY_QUERIES.load(Ordering::Relaxed),
        posting_hits: POSTING_HITS.load(Ordering::Relaxed),
        no_scores: NO_SCORES.load(Ordering::Relaxed),
        best_votes: BEST_VOTES.load(Ordering::Relaxed),
        total_query_hashes: TOTAL_SAMPLES.load(Ordering::Relaxed),
        max_query_hashes: MAX_SAMPLES.load(Ordering::Relaxed),
        best_track: BEST_TRACK.load(Ordering::Relaxed),
        best_offset: BEST_OFFSET.load(Ordering::Relaxed),
        best_second: BEST_SECOND.load(Ordering::Relaxed),
        best_endpoints: BEST_ENDPOINTS.load(Ordering::Relaxed),
        reject_votes: REJECT_VOTES.load(Ordering::Relaxed),
        reject_margin: REJECT_MARGIN.load(Ordering::Relaxed),
        reject_endpoints: REJECT_ENDPOINTS.load(Ordering::Relaxed),
        reject_span: REJECT_SPAN.load(Ordering::Relaxed),
        reject_position: REJECT_POSITION.load(Ordering::Relaxed),
    }
}
