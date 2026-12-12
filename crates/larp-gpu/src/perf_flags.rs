//! Environment-variable feature flags for GPU CPU-overhead optimizations.
//! Established optimizations default to ON; set `<FLAG>=0` or `<FLAG>=off`
//! to disable them. Skipping untouched title lists is on by default; set
//! `LARP_OPT_SKIP_UNTOUCHED_LISTS=0` / `off` to opt out.

use std::sync::OnceLock;

#[inline]
pub(crate) fn env_bool(cell: &OnceLock<bool>, var: &str, label: &str) -> bool {
    *cell.get_or_init(|| {
        let on = flag_on(std::env::var_os(var).as_deref());
        tracing::info!(on, "perf: {label} ({var})");
        on
    })
}

/// Whether a flag's value leaves its optimization on: unset, or anything but
/// `0` / `off`. The value is trimmed first: `set LARP_OPT_COPY_BATCH=0 ` in a
/// `.cmd` keeps the space, and the switch must still turn the path off.
fn flag_on(value: Option<&std::ffi::OsStr>) -> bool {
    value
        .and_then(|v| v.to_str())
        .map(str::trim)
        .is_none_or(|v| v != "0" && !v.eq_ignore_ascii_case("off"))
}

#[inline]
pub(crate) fn fast_heap_tables() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    env_bool(&ON, "LARP_FAST_HEAP_TABLES", "fast heap table cache")
}

#[inline]
pub(crate) fn opt_copy_batch() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    env_bool(
        &ON,
        "LARP_OPT_COPY_BATCH",
        "copy-upload batching & coalescing",
    )
}

#[inline]
pub(crate) fn opt_host_uses_cache() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    env_bool(
        &ON,
        "LARP_OPT_HOST_USES_CACHE",
        "recent host texture-use cache",
    )
}

#[inline]
pub(crate) fn opt_view_mirror() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    env_bool(
        &ON,
        "LARP_OPT_VIEW_MIRROR",
        "descriptor view mirror fast path",
    )
}

#[inline]
pub(crate) fn opt_list_reuse() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    env_bool(
        &ON,
        "LARP_OPT_LIST_REUSE",
        "command-list reset/recycle fast path",
    )
}

#[inline]
pub(crate) fn opt_release_held() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    env_bool(
        &ON,
        "LARP_OPT_RELEASE_HELD",
        "non-blocking release_held + bounded COM reaper",
    )
}

/// Whether to install the title's native fence wait detour on supported builds.
pub fn opt_fence_wait() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    env_bool(&ON, "LARP_OPT_FENCE_WAIT", "title fence wait")
}

#[inline]
pub(crate) fn opt_skip_untouched_lists() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    // Same polarity as the other LARP_OPT_* flags: unset → on; `0`/`off` → off.
    env_bool(
        &ON,
        "LARP_OPT_SKIP_UNTOUCHED_LISTS",
        "skip submitting untouched title command lists",
    )
}

/// Diagnostic ceiling only (default **off**): `prepare_for` / `bind` return
/// immediately and drop the draw or dispatch. Picture is invalid. Used to
/// bound how much of the title frame is the layer's per-draw bind tax
/// (§10.6). Set `LARP_CEILING_SKIP_BIND=1` / `on` / `true` / `yes`.
#[inline]
pub(crate) fn ceiling_skip_bind() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| {
        let on = flag_explicitly_on(std::env::var_os("LARP_CEILING_SKIP_BIND").as_deref());
        tracing::info!(
            on,
            "ceiling: skip bind/prepare (LARP_CEILING_SKIP_BIND); picture invalid when on"
        );
        on
    })
}

/// Opt-in (§10.6): within one list refresh epoch, treat a declared buffer UAV
/// as steady so later binds skip repeat `TableRead` / `GpuWrite` / root UAV
/// refresh. Default **off** (`1` / `on` / `true` / `yes` to enable).
#[inline]
pub(crate) fn opt_steady_uav() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| {
        let on = flag_explicitly_on(std::env::var_os("LARP_OPT_STEADY_UAV").as_deref());
        tracing::info!(on, "perf: steady UAV declare-once (LARP_OPT_STEADY_UAV)");
        on
    })
}

/// Opt-in (§10.6): within one host list part, reuse a single dynamic slot for
/// the same close-filled table constant view `(heap, address, size)`.
/// Default **off** (`1` / `on` / `true` / `yes` to enable).
#[inline]
pub(crate) fn opt_cbv_reuse() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| {
        let on = flag_explicitly_on(std::env::var_os("LARP_OPT_CBV_REUSE").as_deref());
        tracing::info!(
            on,
            "perf: reuse close-filled CBV slots (LARP_OPT_CBV_REUSE)"
        );
        on
    })
}

/// Raise title recording threads to `THREAD_PRIORITY_HIGHEST` on first list
/// reset (never lowers a thread). Default **on** (§10.6 WIN; #3674 / #3751).
#[inline]
pub(crate) fn opt_record_priority() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    // Default **on** (§10.6 WIN; upstream #3674 / #3751). `0` / `off` disables.
    env_bool(
        &ON,
        "LARP_OPT_RECORD_PRIORITY",
        "recording-thread HIGHEST priority",
    )
}

/// Opt-in (§10.6 / #3712): spin ~50 µs on `heapfeed::FEED` before blocking.
/// Default **off**.
#[inline]
pub(crate) fn opt_feed_spin() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| {
        let on = flag_explicitly_on(std::env::var_os("LARP_OPT_FEED_SPIN").as_deref());
        tracing::info!(on, "perf: FEED lock micro-spin (LARP_OPT_FEED_SPIN)");
        on
    })
}

/// Per-list thread-local weak shadow memo for `find_in_list`
/// (`descriptor::host::copy_memo`). Also honors legacy `LARP_COPY_MEMO`.
/// Default **on** (`copymemo-pair-cmp-*` Δ≈−1 ms / ms/1k better; >1 ms gate).
/// `0` / `off` disables.
#[inline]
pub(crate) fn opt_copy_memo() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| {
        let opt = std::env::var_os("LARP_OPT_COPY_MEMO");
        let legacy = std::env::var_os("LARP_COPY_MEMO");
        let on = match (opt.as_deref(), legacy.as_deref()) {
            (Some(v), _) => flag_on(Some(v)),
            (None, Some(v)) => flag_on(Some(v)),
            (None, None) => true,
        };
        tracing::info!(
            on,
            "perf: per-list copy memo (LARP_OPT_COPY_MEMO / LARP_COPY_MEMO)"
        );
        on
    })
}

/// Opt-in (§10.6 bind tax): within one [`crate::draw::State::stand`], cache
/// [`crate::descriptor::Snapshot`] per table slot so build and
/// owed-entry reads share one protected read when the entry fingerprint is
/// unchanged. Default **off**.
#[inline]
pub(crate) fn opt_table_snapshot_reuse() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| {
        let on = flag_explicitly_on(std::env::var_os("LARP_OPT_TABLE_SNAPSHOT_REUSE").as_deref());
        tracing::info!(
            on,
            "perf: per-stand table snapshot reuse (LARP_OPT_TABLE_SNAPSHOT_REUSE)"
        );
        on
    })
}

/// Opt-in (§10.6 bind tax): for transient fills, read table slots without the
/// view-heap stripe, and when `from_before` fingerprints match exactly also
/// carry `Own::View` / `Own::Refused` (not only staged/null/place). Default **off**.
#[inline]
pub(crate) fn opt_exact_prior_carry() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| {
        let on = flag_explicitly_on(std::env::var_os("LARP_OPT_EXACT_PRIOR_CARRY").as_deref());
        tracing::info!(
            on,
            "perf: transient exact prior carry (LARP_OPT_EXACT_PRIOR_CARRY)"
        );
        on
    })
}

/// Opt-in (§10.6 bind tax): within one host-list part, reuse a stable
/// `list_entry` result keyed by the full 32-byte descriptor fingerprint
/// (+ kind + staged_here) when the prior translation was `!owed` /
/// `Lasts::List` and not UAV/Place/bytes. Default **off**.
#[inline]
pub(crate) fn opt_stable_desc() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| {
        let on = flag_explicitly_on(std::env::var_os("LARP_OPT_STABLE_DESC").as_deref());
        tracing::info!(on, "perf: stable descriptor reuse (LARP_OPT_STABLE_DESC)");
        on
    })
}

/// Split large late `submit_cut` batches at safe closed list boundaries so
/// earlier groups reach the GPU while the CPU prepares later ones
/// (`sendprep`). Default **on** (`sendprep-pair` under PresentQueue+CopyMemo:
/// Δ≈−2.2 ms / ms/1k better, ≤−0.5 ms gate). `0` / `off` disables.
#[inline]
pub(crate) fn opt_sendprep() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    env_bool(&ON, "LARP_OPT_SENDPREP", "sendprep split late submissions")
}

/// Also split held `Run` releases (`release_held` → `execute_ordered`).
/// Default **on** when unset (same polarity as [`opt_sendprep`]); `0` / `off`
/// keeps submit_cut SendPrep but leaves held Runs as one `execute_late`.
/// Requires [`opt_sendprep`] on.
#[inline]
pub(crate) fn opt_sendprep_held() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    env_bool(
        &ON,
        "LARP_OPT_SENDPREP_HELD",
        "sendprep split held Run releases",
    )
}

/// Opt-in (upstream #2733): raise submit/pacer/staging worker thread priorities.
/// Default **off** on this tree (RecordPriority already uses HIGHEST on record
/// threads; SMT-off 8c/8t needs a measured A/B before default-on). Enable with
/// `LARP_OPT_THREAD_PRIORITY=1` or `LARP_THREAD_PRIORITY=1`.
#[inline]
pub(crate) fn opt_thread_priority() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| {
        let on = flag_explicitly_on(std::env::var_os("LARP_OPT_THREAD_PRIORITY").as_deref())
            || flag_explicitly_on(std::env::var_os("LARP_THREAD_PRIORITY").as_deref());
        tracing::info!(
            on,
            "perf: host thread priority tiers (LARP_OPT_THREAD_PRIORITY)"
        );
        on
    })
}

/// Opt-in: attach a synthesized identity amplification shader to mesh PSOs
/// (`DispatchMesh(1,1,1)`, zero-byte payload) so AS/MS plumbing can be A/B'd
/// before empty-group `DispatchMesh(0,…)` for df4b/adc5. Default **off**.
#[inline]
pub(crate) fn opt_mesh_amp_empty() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| {
        let on = flag_explicitly_on(std::env::var_os("LARP_OPT_MESH_AMP_EMPTY").as_deref());
        tracing::info!(on, "perf: mesh amp empty (LARP_OPT_MESH_AMP_EMPTY)");
        on
    })
}

/// Opt-in (§10.6): when vertex/index inputs already stand on the host list,
/// skip repeating `Shadow::used_by` / open-lock notes until `bufobj::opened`
/// (or refresh/frame/slots) changes. Still calls `used_again` for window GC.
/// Default **off**.
#[inline]
pub(crate) fn opt_prepare_io() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| {
        let on = flag_explicitly_on(std::env::var_os("LARP_OPT_PREPARE_IO").as_deref());
        tracing::info!(
            on,
            "perf: prepare-draw input-use skip (LARP_OPT_PREPARE_IO)"
        );
        on
    })
}

/// Bind-memo mode (§10.6). **Skip is withdrawn** (coarse fingerprint missed
/// table/fill mutations → wrong picture). Only `count` remains for hit-rate
/// measurement; `1`/`on`/`skip` are forced off.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum BindMemo {
    Off,
    Count,
}

#[inline]
pub(crate) fn opt_bind_memo() -> BindMemo {
    static MODE: OnceLock<BindMemo> = OnceLock::new();
    *MODE.get_or_init(|| {
        let owned = std::env::var_os("LARP_OPT_BIND_MEMO");
        let raw = owned.as_deref().and_then(|v| v.to_str()).map(str::trim);
        let mode = match raw {
            Some(v) if v.eq_ignore_ascii_case("count") => BindMemo::Count,
            Some(v)
                if v == "1"
                    || v.eq_ignore_ascii_case("on")
                    || v.eq_ignore_ascii_case("true")
                    || v.eq_ignore_ascii_case("yes")
                    || v.eq_ignore_ascii_case("skip") =>
            {
                tracing::warn!(
                    requested = v,
                    "LARP_OPT_BIND_MEMO skip withdrawn (picture corruption); forced off"
                );
                BindMemo::Off
            }
            _ => BindMemo::Off,
        };
        tracing::info!(?mode, "perf: bind memo (LARP_OPT_BIND_MEMO); skip disabled");
        mode
    })
}

#[cfg(test)]
fn skip_untouched_in(value: Option<&std::ffi::OsStr>) -> bool {
    flag_on(value)
}

/// Opt-in diagnostic: unset / `0` / `off` stay off; `1` / `on` / `true` / `yes` turn on.
fn flag_explicitly_on(value: Option<&std::ffi::OsStr>) -> bool {
    value
        .and_then(|v| v.to_str())
        .map(str::trim)
        .is_some_and(|v| {
            v == "1"
                || v.eq_ignore_ascii_case("on")
                || v.eq_ignore_ascii_case("true")
                || v.eq_ignore_ascii_case("yes")
        })
}

#[cfg(test)]
mod tests {
    use super::{flag_explicitly_on, flag_on, skip_untouched_in};
    use std::ffi::OsStr;

    #[test]
    fn unset_or_other_values_leave_the_optimization_on() {
        assert!(flag_on(None));
        assert!(flag_on(Some(OsStr::new("1"))));
        assert!(flag_on(Some(OsStr::new("on"))));
        assert!(flag_on(Some(OsStr::new(""))));
    }

    #[test]
    fn zero_or_off_turn_it_off_even_with_spaces() {
        for v in ["0", "off", "OFF", "Off", "0 ", " 0", "off ", "\t0\r\n"] {
            assert!(
                !flag_on(Some(OsStr::new(v))),
                "{v:?} should turn the flag off"
            );
        }
    }

    #[test]
    fn skipping_lists_defaults_on_like_other_opt_flags() {
        assert!(skip_untouched_in(None));
        assert!(skip_untouched_in(Some(OsStr::new(""))));
        assert!(skip_untouched_in(Some(OsStr::new("1"))));
        assert!(skip_untouched_in(Some(OsStr::new("on"))));
        for value in ["0", "off", "OFF", "0 ", " 0", "off "] {
            assert!(!skip_untouched_in(Some(OsStr::new(value))), "{value:?}");
        }
    }

    #[test]
    fn ceiling_skip_bind_is_opt_in() {
        assert!(!flag_explicitly_on(None));
        assert!(!flag_explicitly_on(Some(OsStr::new(""))));
        assert!(!flag_explicitly_on(Some(OsStr::new("0"))));
        assert!(!flag_explicitly_on(Some(OsStr::new("off"))));
        for value in ["1", "on", "ON", "true", "yes", " 1 ", "Yes"] {
            assert!(flag_explicitly_on(Some(OsStr::new(value))), "{value:?}");
        }
    }
}
