use rustfft::{FftPlanner, num_complex::Complex32};

const FFT: usize = 512;
const HOP: usize = 256;
const HPF_POLE: f32 = 0.98;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Fingerprint {
    pub frame: u32,
    pub hash: u32,
}

/// Produce Veyra's independent mixed and per-channel views from interleaved
/// PCM. Duplicate views are omitted so identical channels are queried once.
pub fn audio_views(interleaved: &[f32], channels: usize) -> Vec<(String, Vec<f32>)> {
    if channels > 8 {
        return Vec::new();
    }
    if channels <= 1 {
        return vec![("mid".to_owned(), interleaved.to_vec())];
    }
    let frames = interleaved.len() / channels;
    let mut views = Vec::<(String, Vec<f32>)>::with_capacity(channels + 1);
    let mut mid = Vec::with_capacity(frames);
    for frame in interleaved[..frames * channels].chunks_exact(channels) {
        mid.push(frame.iter().sum::<f32>() / channels as f32);
    }
    views.push(("mid".to_owned(), mid));
    for channel in 0..channels {
        let samples = interleaved[..frames * channels]
            .chunks_exact(channels)
            .map(|frame| frame[channel])
            .collect::<Vec<_>>();
        if !views.iter().any(|(_, old)| old == &samples) {
            views.push((format!("ch{channel}"), samples));
        }
    }
    views
}

/// Build the same 8/6/6-bit landmark fingerprints used by audfprint.
/// Input is mono f32 PCM at the resource's configured rate.
pub fn fingerprints(samples: &[f32], density: f32) -> Vec<Fingerprint> {
    if samples.len() < FFT
        || !samples.iter().any(|x| *x != 0.0)
        || !density.is_finite()
        || density <= 0.0
    {
        return Vec::new();
    }

    // audfprint's TensorFlow STFT reflects 256 samples on both ends before
    // making complete 512 point windows at a 256 sample hop.
    let padded = reflect_pad(samples, FFT / 2);
    let frames = (padded.len() - FFT) / HOP + 1;
    let window: Vec<f32> = (0..FFT)
        .map(|i| 0.5 - 0.5 * (std::f32::consts::TAU * (i + 1) as f32 / (FFT + 1) as f32).cos())
        .collect();
    let mut planner = FftPlanner::<f32>::new();
    let fft = planner.plan_fft_forward(FFT);
    let mut spectrum = vec![Complex32::default(); FFT];
    let bins = FFT / 2;
    let mut log_spec = vec![vec![0.0f32; frames]; bins];
    let mut maximum = 0.0f32;
    for frame in 0..frames {
        let start = frame * HOP;
        for i in 0..FFT {
            spectrum[i] = Complex32::new(padded[start + i] * window[i], 0.0);
        }
        fft.process(&mut spectrum);
        for bin in 0..bins {
            let magnitude = spectrum[bin].norm();
            maximum = maximum.max(magnitude);
            log_spec[bin][frame] = magnitude;
        }
    }
    if maximum == 0.0 {
        return Vec::new();
    }
    let floor = maximum / 1_000_000.0;
    let mean = log_spec
        .iter()
        .flatten()
        .map(|x| x.max(floor).ln())
        .sum::<f32>()
        / (bins * frames) as f32;
    for row in &mut log_spec {
        for x in row {
            *x = x.max(floor).ln() - mean;
        }
    }

    // Frequency-wise first order high pass (scipy.signal.lfilter([1,-1], [1,-.98])).
    let pole = HPF_POLE.powf((1.0f32).sqrt());
    for row in &mut log_spec {
        let mut prior_x = 0.0;
        let mut prior_y = 0.0;
        for x in row {
            let current = *x;
            *x = current - prior_x + pole * prior_y;
            prior_x = current;
            prior_y = *x;
        }
    }

    let decay = 1.0 - 0.01 * density * (HOP as f32 / 352.8).sqrt() / 35.0;
    let decay = decay.clamp(0.8, 1.0);
    let mut peaks = vec![false; bins * frames];
    let mut threshold = vec![0.0f32; bins];
    for bin in 0..bins {
        let initial = log_spec[bin][..frames.min(10)]
            .iter()
            .copied()
            .fold(f32::NEG_INFINITY, f32::max);
        threshold[bin] = initial;
    }
    spread_threshold(&mut threshold, 30.0);
    for frame in 0..frames {
        let mut candidates = Vec::new();
        for bin in 0..bins {
            let v = log_spec[bin][frame];
            let left = if bin == 0 {
                true
            } else {
                v >= log_spec[bin - 1][frame]
            };
            let right = if bin + 1 == bins {
                true
            } else {
                v > log_spec[bin + 1][frame]
            };
            if left && right && v > threshold[bin] {
                candidates.push((v, bin));
            }
        }
        candidates.sort_by(|a, b| b.0.total_cmp(&a.0).then_with(|| b.1.cmp(&a.1)));
        for (value, bin) in candidates.into_iter().take(5) {
            peaks[frame * bins + bin] = true;
            spread_one(&mut threshold, bin, value, 30.0);
        }
        threshold.iter_mut().for_each(|x| *x *= decay);
    }
    // Reverse threshold pass removes weak peaks immediately before strong ones.
    let mut backward: Vec<f32> = log_spec.iter().map(|row| row[frames - 1]).collect();
    spread_threshold(&mut backward, 30.0);
    for frame in (0..frames).rev() {
        let mut candidates = Vec::new();
        for bin in 0..bins {
            if peaks[frame * bins + bin] {
                candidates.push((log_spec[bin][frame], bin));
            }
        }
        candidates.sort_by(|a, b| b.0.total_cmp(&a.0).then_with(|| b.1.cmp(&a.1)));
        for (value, bin) in candidates {
            if value >= backward[bin] {
                spread_one(&mut backward, bin, value, 30.0);
                if frame + 1 < frames {
                    peaks[(frame + 1) * bins + bin] = false;
                }
            } else {
                peaks[frame * bins + bin] = false;
            }
        }
        backward.iter_mut().for_each(|x| *x *= decay);
    }

    let mut by_frame = vec![Vec::<usize>::new(); frames];
    for frame in 0..frames {
        for bin in 0..bins {
            if peaks[frame * bins + bin] {
                by_frame[frame].push(bin);
            }
        }
    }
    let mut output = Vec::new();
    for frame in 0..frames {
        for &first in &by_frame[frame] {
            let mut fanout = 0;
            for later in frame + 2..(frame + 63).min(frames) {
                for &second in &by_frame[later] {
                    let delta_f = second as isize - first as isize;
                    if delta_f.unsigned_abs() < 31 {
                        let hash = ((first as u32 & 0xff) << 12)
                            | (((delta_f as u32) & 0x3f) << 6)
                            | ((later - frame) as u32 & 0x3f);
                        output.push(Fingerprint {
                            frame: frame as u32,
                            hash,
                        });
                        fanout += 1;
                        if fanout == 3 {
                            break;
                        }
                    }
                }
                if fanout == 3 {
                    break;
                }
            }
        }
    }
    output
}

/// Probe one quantization step in each of the three hash fields, exactly like
/// Veyra's native frontend (`gs_stream::Session::match`). Peak bins move by one
/// bin after a different resampler, codec or mixer, and the 8/6/6 packing puts
/// the anchor bin in the high bits, so an exact-only lookup silently drops most
/// true landmarks while leaving the noise floor untouched.
///
/// The caller keeps the *original* hash on every hit so all seven probes count
/// as one query event, matching the native `used`/`distinct_hashes` rule.
pub fn neighbor_hashes(hash: u32, out: &mut Vec<u32>) {
    out.clear();
    out.push(hash);
    let anchor = ((hash >> 12) & 0xff) as i32;
    let delta = ((hash >> 6) & 0x3f) as i32;
    let delta = (delta ^ 0x20) - 0x20;
    let span = (hash & 0x3f) as i32;
    let tail = hash & 0x0fff;
    for step in [-1, 1] {
        let moved = anchor + step;
        if (0..=0xff).contains(&moved) {
            out.push(((moved as u32) << 12) | tail);
        }
        let moved = delta + step;
        if (-30..=30).contains(&moved) {
            out.push(
                (hash & 0x0ff000) | (((moved as u32) & 0x3f) << 6) | (hash & 0x3f),
            );
        }
        let moved = span + step;
        if (1..=0x3f).contains(&moved) {
            out.push((hash & 0x0fffc0) | moved as u32);
        }
    }
}

fn reflect_pad(input: &[f32], pad: usize) -> Vec<f32> {
    if input.is_empty() {
        return Vec::new();
    }
    let mut out = Vec::with_capacity(input.len() + pad * 2);
    for i in (1..=pad).rev() {
        let index = i.min(input.len() - 1);
        out.push(input[index]);
    }
    out.extend_from_slice(input);
    for i in 0..pad {
        let index = input.len().saturating_sub(2 + i).min(input.len() - 1);
        out.push(input[index]);
    }
    out
}

fn spread_threshold(values: &mut [f32], sigma: f32) {
    let peaks: Vec<_> = (0..values.len())
        .filter(|&i| {
            (i == 0 || values[i] >= values[i - 1])
                && (i + 1 == values.len() || values[i] > values[i + 1])
        })
        .map(|i| (i, values[i]))
        .collect();
    values.fill(0.0);
    for (position, value) in peaks {
        spread_one(values, position, value, sigma);
    }
}

fn spread_one(values: &mut [f32], center: usize, peak: f32, sigma: f32) {
    let radius = (sigma * 5.0).ceil() as isize;
    for delta in -radius..=radius {
        let i = center as isize + delta;
        if (0..values.len() as isize).contains(&i) {
            let bump = peak * (-0.5 * (delta as f32 / sigma).powi(2)).exp();
            values[i as usize] = values[i as usize].max(bump);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn channel_views_keep_distinct_channels_and_skip_duplicates() {
        let views = audio_views(&[1.0, 1.0, 0.0, 2.0, 0.0, 2.0], 2);
        assert_eq!(views.len(), 3);
        assert_eq!(views[0].0, "mid");
        assert_eq!(views[0].1, [1.0, 1.0, 1.0]);
        assert_eq!(views[1].0, "ch0");
        assert_eq!(views[1].1, [1.0, 0.0, 0.0]);
        assert_eq!(views[2].0, "ch1");
        assert_eq!(views[2].1, [1.0, 2.0, 2.0]);

        let duplicate = audio_views(&[1.0, 1.0, 2.0, 2.0], 2);
        assert_eq!(duplicate.len(), 1);
    }

    #[test]
    fn silence_produces_no_landmarks() {
        assert!(fingerprints(&vec![0.0; RATE_FOR_TEST], 70.0).is_empty());
    }

    #[test]
    fn landmark_hashes_are_deterministic_and_20_bit() {
        let samples = (0..11_025)
            .map(|i| {
                let t = i as f32 / 11_025.0;
                (std::f32::consts::TAU * (170.0 * t + 900.0 * t * t)).sin()
            })
            .collect::<Vec<_>>();
        let first = fingerprints(&samples, 70.0);
        assert!(!first.is_empty());
        assert!(first.iter().all(|p| p.hash < (1 << 20)));
        assert_eq!(first, fingerprints(&samples, 70.0));
    }

    #[test]
    fn neighbor_hashes_cover_one_step_per_field() {
        // f1 = 0x40, df = -3 (stored 0x3d), dt = 10
        let hash = (0x40u32 << 12) | (0x3du32 << 6) | 10;
        let mut probes = Vec::new();
        neighbor_hashes(hash, &mut probes);
        assert_eq!(probes.len(), 7, "{probes:x?}");
        assert_eq!(probes[0], hash);
        assert!(probes.contains(&((0x3fu32 << 12) | (0x3du32 << 6) | 10)));
        assert!(probes.contains(&((0x41u32 << 12) | (0x3du32 << 6) | 10)));
        // -3 -> -4 (0x3c) and -2 (0x3e)
        assert!(probes.contains(&((0x40u32 << 12) | (0x3cu32 << 6) | 10)));
        assert!(probes.contains(&((0x40u32 << 12) | (0x3eu32 << 6) | 10)));
        assert!(probes.contains(&((0x40u32 << 12) | (0x3du32 << 6) | 9)));
        assert!(probes.contains(&((0x40u32 << 12) | (0x3du32 << 6) | 11)));
        assert!(probes.iter().all(|h| *h < (1 << 20)));
        // Edges stay inside the 20 bit field.
        neighbor_hashes((0xffu32 << 12) | 0x0fff, &mut probes);
        assert!(probes.iter().all(|h| *h < (1 << 20)), "{probes:x?}");
        assert_eq!(probes.len(), 5, "{probes:x?}");
    }

    const RATE_FOR_TEST: usize = 11_025;
}
