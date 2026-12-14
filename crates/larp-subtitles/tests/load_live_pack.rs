//! Smoke test: load the real published resource pack from disk and report
//! per-resource engine config. Ignored by default because it needs the pack.
//! Run with: cargo test -p larp-subtitles --test load_live_pack -- --ignored --nocapture

use std::path::PathBuf;

#[test]
#[ignore = "requires an installed GameSub resource pack"]
fn load_live_pack_reports_min_votes() {
    let root = PathBuf::from(
        std::env::var("GAMESUB_PACK")
            .unwrap_or_else(|_| "F:/GTA.6.Recomp-InsaneRamZes/larp/data/7952987A/subtitles".into()),
    );
    match larp_subtitles::SubtitleEngine::open(&root, "zh-Hans") {
        Ok(engine) => {
            println!("opened pack OK");
            println!("window={} step={}", engine.capture_window_seconds(), engine.capture_step_seconds());
        }
        Err(e) => {
            // Print the full anyhow chain to reveal the inner cause.
            println!("OPEN FAILED: {e:?}");
            panic!("resource pack failed to load");
        }
    }
}
