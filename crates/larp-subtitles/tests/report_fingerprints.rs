//! Report fingerprint volume and hash distribution for a captured WAV, and
//! compare it against the library's posting histogram. This answers whether the
//! capture is producing a healthy landmark set and whether its hashes overlap
//! the library at all. Ignored by default.

use std::collections::HashMap;
use std::path::PathBuf;

fn read_wav(path: &std::path::Path) -> (Vec<f32>, usize, u32) {
    let bytes = std::fs::read(path).expect("read wav");
    let channels = u16::from_le_bytes([bytes[22], bytes[23]]) as usize;
    let rate = u32::from_le_bytes([bytes[24], bytes[25], bytes[26], bytes[27]]);
    let mut at = 12usize;
    let mut data = &bytes[44..];
    while at + 8 <= bytes.len() {
        let size = u32::from_le_bytes([
            bytes[at + 4],
            bytes[at + 5],
            bytes[at + 6],
            bytes[at + 7],
        ]) as usize;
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

#[test]
#[ignore = "requires a captured WAV"]
fn report_capture_fingerprints() {
    let wav =
        PathBuf::from(std::env::var("GAMESUB_WAV").unwrap_or_else(|_| "F:/sub_dump_fixed.wav".into()));
    let (samples, channels, rate) = read_wav(&wav);
    let frames = samples.len() / channels;
    // Mono mix, matching audio_views()[0].
    let mono = (0..frames)
        .map(|i| {
            (0..channels)
                .map(|c| samples[i * channels + c])
                .sum::<f32>()
                / channels as f32
        })
        .collect::<Vec<_>>();
    println!("frames {frames} rate {rate} sec {:.1}", frames as f64 / rate as f64);

    let window = (6.0 * rate as f32) as usize;
    let step = (0.125 * rate as f32) as usize;
    let mut total = 0usize;
    let mut windows = 0usize;
    let mut hist = HashMap::<u32, usize>::new();
    let mut start = window;
    while start <= frames {
        let seg = &mono[start - window..start];
        let prints = larp_subtitles::fingerprints(seg, 70.0);
        total += prints.len();
        windows += 1;
        for p in prints {
            *hist.entry(p.hash).or_default() += 1;
        }
        start += step;
    }
    println!(
        "windows {windows} total_hashes {total} avg_per_window {:.1} distinct {}",
        total as f64 / windows.max(1) as f64,
        hist.len()
    );
    // Hash byte layout: f1<<12 | df<<6 | dt. Report top f1 bins.
    let mut f1 = HashMap::<u32, usize>::new();
    for (h, c) in &hist {
        *f1.entry((h >> 12) & 0xff).or_default() += c;
    }
    let mut bins = f1.into_iter().collect::<Vec<_>>();
    bins.sort_by(|a, b| b.1.cmp(&a.1));
    println!("top f1 bins (bin:count): {:?}", &bins[..bins.len().min(12)]);
}
