//! Replay a captured WAV through the real matcher and report what it finds.
//! Ignored by default; run with:
//!   cargo test -p larp-subtitles --test replay_capture -- --ignored --nocapture
//! Environment:
//!   GAMESUB_PACK   resource pack root
//!   GAMESUB_WAV    captured 11025 Hz stereo 16-bit WAV
//!   GAMESUB_LANG   subtitle language (default zh-Hans)

use std::path::PathBuf;

fn read_wav(path: &std::path::Path) -> (Vec<f32>, usize, u32) {
    let bytes = std::fs::read(path).expect("read wav");
    assert!(bytes.len() > 44, "wav too small");
    let channels = u16::from_le_bytes([bytes[22], bytes[23]]) as usize;
    let rate = u32::from_le_bytes([bytes[24], bytes[25], bytes[26], bytes[27]]);
    let bits = u16::from_le_bytes([bytes[34], bytes[35]]) as usize;
    let mut data = &bytes[44..];
    // Skip any extra chunks by scanning for 'data'.
    let mut at = 12usize;
    while at + 8 <= bytes.len() {
        let tag = &bytes[at..at + 4];
        let size = u32::from_le_bytes([
            bytes[at + 4],
            bytes[at + 5],
            bytes[at + 6],
            bytes[at + 7],
        ]) as usize;
        if tag == b"data" {
            data = &bytes[at + 8..(at + 8 + size).min(bytes.len())];
            break;
        }
        at += 8 + size + (size & 1);
    }
    assert_eq!(bits, 16, "expected 16-bit PCM");
    let samples = data
        .chunks_exact(2)
        .map(|c| i16::from_le_bytes([c[0], c[1]]) as f32 / 32_768.0)
        .collect::<Vec<_>>();
    (samples, channels, rate)
}

#[test]
#[ignore = "requires a resource pack and a captured WAV"]
fn replay_capture_reports_matches() {
    let pack = PathBuf::from(
        std::env::var("GAMESUB_PACK")
            .unwrap_or_else(|_| "F:/GTA.6.Recomp-InsaneRamZes/larp/data/7952987A/subtitles".into()),
    );
    let wav = PathBuf::from(std::env::var("GAMESUB_WAV").unwrap_or_else(|_| "F:/sub_dump.wav".into()));
    let language = std::env::var("GAMESUB_LANG").unwrap_or_else(|_| "zh-Hans".into());

    let (samples, channels, rate) = read_wav(&wav);
    println!(
        "wav: {} frames, {} ch, {} Hz, {:.2} s",
        samples.len() / channels,
        channels,
        rate,
        samples.len() as f64 / channels as f64 / rate as f64
    );
    assert_eq!(rate, 11_025, "capture must be 11025 Hz");

    let mut engine = larp_subtitles::SubtitleEngine::open(&pack, &language)
        .unwrap_or_else(|e| panic!("open pack: {e:?}"));
    let window = (engine.capture_window_seconds() * rate as f32).round() as usize;
    let warmup = (engine.capture_warmup_seconds() * rate as f32).round() as usize;
    let step = (engine.capture_step_seconds() * rate as f32).round().max(1.0) as usize;
    println!("window {window} warmup {warmup} step {step}");

    let frames = samples.len() / channels;
    // Feed a full window each step. Before enough audio has arrived, pad the
    // front with silence so the slice always has `window` frames.
    let mut start = step;
    let mut matches = 0;

    while start <= frames {
        let lo = start.saturating_sub(window);
        let mut slice = vec![0.0f32; (start - lo) * channels];
        slice.copy_from_slice(&samples[lo * channels..start * channels]);
        if lo == 0 && start < window {
            let pad = (window - start) * channels;
            let mut padded = vec![0.0f32; pad];
            padded.extend_from_slice(&slice);
            slice = padded;
        }
        let events = engine.step_interleaved(&slice, channels, start as f64 / rate as f64);
        for event in &events {
            matches += 1;
            println!(
                "match @{:.2}s [{}] {} pos={:.2} title={} zh={}",
                start as f64 / rate as f64,
                event.channel,
                event.audio_id,
                event.position,
                event.title,
                event.translation
            );
        }
        start += step;
    }
    let diag = larp_subtitles::diag::snapshot();
    println!(
        "DONE matches={matches} best_votes={} probes={} top_track={} top_votes={} second={} endpoints={}",
        diag.best_votes, diag.probes, diag.best_track, diag.best_votes, diag.best_second, diag.best_endpoints
    );
    println!(
        "rejected: votes={} margin={} endpoints={} span={} position={}",
        diag.reject_votes, diag.reject_margin, diag.reject_endpoints, diag.reject_span, diag.reject_position
    );
}
