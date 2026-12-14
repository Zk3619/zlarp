//! Directly measure what fraction of a captured WAV's landmark hashes exist in
//! each library index. A recording that is actually in the library shows a high
//! presence rate; unrelated audio only hits generic collisions. Ignored by
//! default.

use std::collections::HashSet;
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
#[ignore = "requires a resource pack and a captured WAV"]
fn measure_index_coverage() {
    let pack = PathBuf::from(
        std::env::var("GAMESUB_PACK")
            .unwrap_or_else(|_| "F:/GTA.6.Recomp-InsaneRamZes/larp/data/7952987A/subtitles".into()),
    );
    let wav =
        PathBuf::from(std::env::var("GAMESUB_WAV").unwrap_or_else(|_| "F:/sub_dump_fixed.wav".into()));
    let (samples, channels, rate) = read_wav(&wav);
    let frames = samples.len() / channels;
    let mono = (0..frames)
        .map(|i| (0..channels).map(|c| samples[i * channels + c]).sum::<f32>() / channels as f32)
        .collect::<Vec<_>>();

    // Collect every distinct hash from the whole capture.
    let window = (6.0 * rate as f32) as usize;
    let step = (0.125 * rate as f32) as usize;
    let mut hashes = HashSet::<u32>::new();
    let mut start = window;
    while start <= frames {
        for p in larp_subtitles::fingerprints(&mono[start - window..start], 70.0) {
            hashes.insert(p.hash);
        }
        start += step;
    }
    println!("capture distinct hashes: {}", hashes.len());

    for (id, dir, prefix, sig, cap) in [
        ("radio", "radio", "postings", "[1, 11025, 70, 512, 256]", 240u32),
        ("music", "music", "postings", "[1, 11025, 70, 512, 256]", 240),
    ] {
        let index_path = pack.join(dir).join(format!("{prefix}.index.json"));
        if !index_path.is_file() {
            println!("{id}: index missing at {}", index_path.display());
            continue;
        }
        let db = pack.join(dir).join("tracks.sqlite");
        let index = match larp_subtitles::CompactIndex::open(&index_path, &db, sig, cap) {
            Ok(i) => i,
            Err(e) => {
                println!("{id}: open failed {e:?}");
                continue;
            }
        };
        let mut present = 0usize;
        let mut total_postings = 0usize;
        for &h in &hashes {
            let mut any = false;
            for _ in index.postings(h) {
                any = true;
                total_postings += 1;
            }
            if any {
                present += 1;
            }
        }
        println!(
            "{id}: {present}/{} hashes present ({:.1}%), postings {total_postings}",
            hashes.len(),
            present as f64 / hashes.len().max(1) as f64 * 100.0
        );
    }
}
