//! End-to-end self test: fingerprint a long synthetic signal, build an index
//! from it, then query sliding windows through the same voting code. If the
//! windowed query cannot find the reference it was cut from, the pipeline is
//! broken; if it can, low votes on real captures mean the audio is not in the
//! library.

use std::collections::{BTreeMap, HashMap, HashSet};

fn signal(len: usize) -> Vec<f32> {
    let mut state = 0x2545_f491_4f6c_dd1du64;
    let mut next = || {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        (state >> 11) as f32 / (1u64 << 53) as f32
    };
    let rate = 11_025.0f32;
    (0..len)
        .map(|i| {
            let t = i as f32 / rate;
            // Slowly moving harmonic stack plus filtered noise: speech and
            // music both look like this to a landmark analyzer.
            let f0 = 110.0 + 40.0 * (std::f32::consts::TAU * 0.07 * t).sin();
            let mut v = 0.0;
            for k in 1..=6 {
                v += (std::f32::consts::TAU * f0 * k as f32 * t
                    + 0.4 * (std::f32::consts::TAU * (0.3 * k as f32) * t).sin())
                .sin()
                    / k as f32;
            }
            let noise = next() * 2.0 - 1.0;
            let env = 0.6 + 0.4 * (std::f32::consts::TAU * 0.9 * t).sin();
            0.3 * env * (v + 0.5 * noise)
        })
        .collect()
}

fn votes_for(
    index: &HashMap<u32, Vec<(u32, u32)>>,
    window: &[f32],
    density: f32,
    neighbors: bool,
) -> (u32, u32, i32) {
    let mut query = BTreeMap::<u32, HashSet<u32>>::new();
    for shift in [0usize, 128] {
        if shift < window.len() {
            for fp in larp_subtitles::fingerprints(&window[shift..], density) {
                query
                    .entry(fp.hash)
                    .or_default()
                    .insert(fp.frame + (shift / 256) as u32);
            }
        }
    }
    let mut scores = BTreeMap::<(u32, i32), Vec<(u32, u32)>>::new();
    let mut probes = Vec::with_capacity(7);
    for (&hash, times) in &query {
        if neighbors {
            larp_subtitles::neighbor_hashes(hash, &mut probes);
        } else {
            probes.clear();
            probes.push(hash);
        }
        for &probe in &probes {
            for &(track, frame) in index.get(&probe).map(Vec::as_slice).unwrap_or_default() {
                for &time in times {
                    scores
                        .entry((track, frame as i32 - time as i32))
                        .or_default()
                        .push((hash, time));
                }
            }
        }
    }
    let mut best = (0u32, 0u32, 0i32);
    for (&(track, offset), hits) in &scores {
        let unique: HashSet<_> = hits.iter().copied().collect();
        let count = unique.iter().map(|(h, _)| *h).collect::<HashSet<_>>().len() as u32;
        if count > best.0 {
            best = (count, track, offset);
        }
    }
    best
}

#[test]
#[ignore = "diagnostic"]
fn windowed_query_finds_the_reference_it_was_cut_from() {
    let rate = 11_025usize;
    let reference = signal(rate * 60);
    // Library side: fingerprint the whole recording in one pass.
    let mut index = HashMap::<u32, Vec<(u32, u32)>>::new();
    for fp in larp_subtitles::fingerprints(&reference, 70.0) {
        index.entry(fp.hash).or_default().push((7, fp.frame));
    }
    println!("index hashes {} postings {}", index.len(), index.values().map(Vec::len).sum::<usize>());

    for window_seconds in [2.35f32, 6.0] {
        let window = (window_seconds * rate as f32) as usize;
        let step = (0.5 * rate as f32) as usize;
        let mut exact = Vec::new();
        let mut probed = Vec::new();
        let mut start = window + step * 8;
        while start + step <= reference.len() {
            let slice = &reference[start - window..start];
            exact.push(votes_for(&index, slice, 70.0, false).0);
            probed.push(votes_for(&index, slice, 70.0, true).0);
            start += step;
        }
        let summary = |v: &Vec<u32>| {
            let mut sorted = v.clone();
            sorted.sort_unstable();
            let n = sorted.len();
            (
                sorted[0],
                sorted[n / 2],
                sorted[n - 1],
                sorted.iter().filter(|x| **x < 6).count(),
            )
        };
        println!(
            "window {window_seconds}s steps {} exact(min,med,max,below6) {:?} probed {:?}",
            exact.len(),
            summary(&exact),
            summary(&probed)
        );
    }
}
