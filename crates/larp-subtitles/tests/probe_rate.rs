//! Ask whether the captured audio matches the library at all, and whether a
//! small playback-rate error explains the low vote counts. Ignored by default.
//!
//!   GAMESUB_PACK  resource pack root
//!   GAMESUB_WAV   captured 11025 Hz stereo 16-bit WAV
//!   GAMESUB_LIB   channel directory to test (default: music)

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

fn read_wav(path: &Path) -> (Vec<f32>, usize, u32) {
    let bytes = std::fs::read(path).expect("read wav");
    let channels = u16::from_le_bytes([bytes[22], bytes[23]]) as usize;
    let rate = u32::from_le_bytes([bytes[24], bytes[25], bytes[26], bytes[27]]);
    let mut at = 12usize;
    let mut data = &bytes[44..];
    while at + 8 <= bytes.len() {
        let size =
            u32::from_le_bytes([bytes[at + 4], bytes[at + 5], bytes[at + 6], bytes[at + 7]]) as usize;
        if &bytes[at..at + 4] == b"data" {
            data = &bytes[at + 8..(at + 8 + size).min(bytes.len())];
            break;
        }
        at += 8 + size + (size & 1);
    }
    let samples = data
        .chunks_exact(2)
        .map(|c| i16::from_le_bytes([c[0], c[1]]) as f32 / 32_768.0)
        .collect();
    (samples, channels, rate)
}

/// Linear interpolation resample; only used to test gross speed errors.
fn scale(input: &[f32], factor: f64) -> Vec<f32> {
    let out_len = (input.len() as f64 * factor).round() as usize;
    (0..out_len)
        .map(|i| {
            let x = i as f64 / factor;
            let i0 = x.floor() as usize;
            let frac = (x - i0 as f64) as f32;
            let a = input.get(i0).copied().unwrap_or(0.0);
            let b = input.get(i0 + 1).copied().unwrap_or(a);
            a + (b - a) * frac
        })
        .collect()
}

fn best_votes(
    index: &larp_subtitles::CompactIndex,
    samples: &[f32],
    density: f32,
) -> (u32, u32, i32, usize) {
    let mut query = BTreeMap::<u32, Vec<u32>>::new();
    for shift in [0usize, 128] {
        if shift < samples.len() {
            for fp in larp_subtitles::fingerprints(&samples[shift..], density) {
                let entry = query.entry(fp.hash).or_default();
                let time = fp.frame + (shift / 256) as u32;
                if !entry.contains(&time) {
                    entry.push(time);
                }
            }
        }
    }
    let mut scores = BTreeMap::<(u32, i32), Vec<(u32, u32)>>::new();
    let mut probes = Vec::with_capacity(7);
    for (&hash, times) in &query {
        larp_subtitles::neighbor_hashes(hash, &mut probes);
        for &probe in &probes {
            for posting in index.postings(probe) {
                for &time in times {
                    scores
                        .entry((posting.track, posting.frame as i32 - time as i32))
                        .or_default()
                        .push((hash, time));
                }
            }
        }
    }
    let mut best = (0u32, 0u32, 0i32, 0usize);
    for (&(track, offset), hits) in &scores {
        let unique: std::collections::HashSet<_> = hits.iter().copied().collect();
        let count = unique.iter().map(|(h, _)| *h).collect::<std::collections::HashSet<_>>().len();
        if count as u32 > best.0 {
            best = (count as u32, track, offset, unique.len());
        }
    }
    (best.0, best.1, best.2, best.3)
}

#[test]
#[ignore = "requires a resource pack and a captured WAV"]
fn probe_playback_rate() {
    let pack = PathBuf::from(
        std::env::var("GAMESUB_PACK")
            .unwrap_or_else(|_| "F:/GTA.6.Recomp-InsaneRamZes/larp/data/7952987A/subtitles".into()),
    );
    let wav = PathBuf::from(std::env::var("GAMESUB_WAV").unwrap_or_else(|_| "F:/sub_dump_fixed.wav".into()));
    let library = std::env::var("GAMESUB_LIB").unwrap_or_else(|_| "music".into());
    let dir = pack.join(&library);

    let index = larp_subtitles::CompactIndex::open(
        &dir.join("postings.index.json"),
        &dir.join("tracks.sqlite"),
        "[1, 11025, 70, 512, 256]",
        240,
    )
    .expect("open index");

    let (samples, channels, rate) = read_wav(&wav);
    let frames = samples.len() / channels;
    let mono = (0..frames)
        .map(|i| {
            (0..channels).map(|c| samples[i * channels + c]).sum::<f32>() / channels as f32
        })
        .collect::<Vec<_>>();
    println!("{}: {} frames {} Hz", library, frames, rate);

    // 8 s of the loud region, well clear of the silent lead-in.
    let start = (24.0 * rate as f64) as usize;
    let span = (8.0 * rate as f64) as usize;
    let segment = &mono[start..(start + span).min(frames)];
    for factor in [0.94, 0.96, 0.98, 0.99, 0.995, 1.0, 1.005, 1.01, 1.02, 1.04, 1.06] {
        let scaled = scale(segment, factor);
        let (votes, track, offset, endpoints) = best_votes(&index, &scaled, 70.0);
        println!(
            "factor {factor:.3} -> best_votes {votes} track {track} offset {offset} hits {endpoints}"
        );
    }
}
