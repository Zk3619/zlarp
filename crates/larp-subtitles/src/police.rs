//! Police dispatch annotations and pursuit reset audio, read directly from
//! the published SQLite package with the crate's pure Rust SQLite reader.

use std::{
    collections::BTreeMap,
    fs::File,
    io::{Read, Seek, SeekFrom},
    path::Path,
    sync::OnceLock,
};

use anyhow::{Context, Result, ensure};
use flate2::read::ZlibDecoder;
use rustfft::num_complex::Complex32;
use serde_json::Value as Json;

use crate::sqlite::{Database, blob, integer, text};

#[derive(Clone, Debug, Default, PartialEq)]
pub struct PoliceSnapshot {
    pub category: String,
    pub metadata_status: String,
    pub speaker_role: String,
    pub summary: String,
    pub state: BTreeMap<String, Json>,
    pub planned: BTreeMap<String, Json>,
}

#[derive(Clone, Debug)]
pub struct PoliceMetadata {
    rows: BTreeMap<String, Json>,
}

#[derive(Clone, Debug)]
pub struct DctTemplates {
    entries: Vec<(u64, u32)>,
    packet_path: std::path::PathBuf,
}

#[derive(Clone, Debug)]
pub struct SpectralTemplates {
    entries: BTreeMap<u32, (u64, u32)>,
    packet_path: std::path::PathBuf,
}

#[derive(Clone, Debug)]
struct DctPacket {
    width: usize,
    samples: usize,
    positions: Vec<Vec<usize>>,
    values: Vec<Vec<f32>>,
}

impl DctTemplates {
    pub fn open(
        path: &Path,
        expected_resource: &str,
        expected_revision: &str,
        fingerprint: &str,
    ) -> Result<Self> {
        let metadata: Json = serde_json::from_slice(&std::fs::read(path)?)
            .with_context(|| format!("parsing DCT template index {}", path.display()))?;
        ensure!(
            metadata["format"].as_str() == Some("police-dct-templates-v1"),
            "unsupported police DCT template format"
        );
        ensure!(
            metadata["filter"].as_str() == Some("butter4-300-3500-causal-emphasis09-v1"),
            "unsupported police DCT template filter"
        );
        ensure!(
            metadata["resource_id"].as_str() == Some(expected_resource),
            "police DCT resource identity differs"
        );
        ensure!(
            metadata["audio_revision"].as_str() == Some(expected_revision),
            "police DCT revision differs from track database"
        );
        ensure!(
            metadata["fingerprint"].as_str() == Some(fingerprint),
            "police DCT fingerprint settings differ"
        );
        ensure!(
            metadata["rate"].as_u64() == Some(11_025),
            "unsupported police DCT sample rate"
        );
        let entries_path = template_sibling(path, "entries.npy");
        let packet_path = template_sibling(path, "packets.bin");
        let raw = std::fs::read(&entries_path)
            .with_context(|| format!("reading {}", entries_path.display()))?;
        let (_, payload) = npy_payload(&raw)?;
        ensure!(
            payload.len() % 12 == 0,
            "DCT entry table contains a partial row"
        );
        let entries = payload
            .chunks_exact(12)
            .map(|row| {
                (
                    u64::from_le_bytes(row[..8].try_into().unwrap()),
                    u32::from_le_bytes(row[8..12].try_into().unwrap()),
                )
            })
            .collect::<Vec<_>>();
        ensure!(
            entries.len() as u64 == metadata["tracks"].as_u64().unwrap_or(0) + 1,
            "DCT entries do not cover track IDs"
        );
        ensure!(packet_path.is_file(), "DCT packet data is missing");
        ensure!(
            std::fs::metadata(&packet_path)?.len()
                == metadata["packet_bytes"].as_u64().unwrap_or(0),
            "DCT packet data size differs from template index"
        );
        Ok(Self {
            entries,
            packet_path,
        })
    }

    fn packet(&self, track: u32) -> Result<Option<DctPacket>> {
        let Some(&(offset, bytes)) = self.entries.get(track as usize) else {
            return Ok(None);
        };
        if bytes == 0 {
            return Ok(None);
        }
        let mut file = File::open(&self.packet_path)?;
        file.seek(SeekFrom::Start(offset))?;
        let mut compressed = vec![0; bytes as usize];
        file.read_exact(&mut compressed)?;
        ensure!(compressed.len() >= 20, "truncated DCT packet header");
        let mut decoder = ZlibDecoder::new(&compressed[20..]);
        let mut raw = compressed[..20].to_vec();
        decoder.read_to_end(&mut raw)?;
        decode_dct_packet(&raw).map(Some)
    }

    pub fn validate_packet(&self, track: u32) -> Result<bool> {
        Ok(self.packet(track)?.is_some())
    }

    pub fn confirms(&self, track: u32, position: f64, audio: &[f32], rate: u32) -> bool {
        let Ok(Some(reference)) = self.packet(track) else {
            return false;
        };
        if rate != 11_025 || audio.len() < 176 * 8 || reference.width == 0 || reference.samples == 0
        {
            return false;
        }
        let filtered = dct_filter(audio);
        let blocks = filtered
            .chunks_exact(reference.width)
            .map(|block| {
                let norm = block.iter().map(|x| x * x).sum::<f32>().sqrt().max(1e-8);
                dct(block)
                    .into_iter()
                    .map(|value| value / norm)
                    .collect::<Vec<_>>()
            })
            .collect::<Vec<_>>();
        if blocks.is_empty() {
            return false;
        }
        let elapsed = (position - audio.len() as f64 / f64::from(rate)).max(0.0);
        let first_ref = (elapsed * f64::from(rate) / reference.width as f64).round() as usize;
        let mut scores = Vec::new();
        let mut used = 0usize;
        for (i, block) in blocks.iter().enumerate() {
            let r = first_ref + i;
            if r >= reference.values.len() {
                break;
            }
            let positions = &reference.positions[r];
            let expected = &reference.values[r];
            if positions.len() != expected.len() || positions.is_empty() {
                continue;
            }
            let dot = positions
                .iter()
                .zip(expected)
                .map(|(&k, &v)| block.get(k).copied().unwrap_or(0.0) * v)
                .sum::<f32>();
            let aa = positions
                .iter()
                .map(|&k| block.get(k).copied().unwrap_or(0.0).powi(2))
                .sum::<f32>();
            let bb = expected.iter().map(|v| v * v).sum::<f32>();
            if aa > 1e-10 && bb > 1e-10 {
                scores.push((dot / (aa * bb).sqrt()).clamp(-1.0, 1.0));
                used += 1;
            }
        }
        let coverage = used as f32 / blocks.len() as f32;
        if coverage < 0.75 || scores.len() < 8 {
            return false;
        }
        scores.sort_by(f32::total_cmp);
        let robust = scores.iter().skip(scores.len() / 5).sum::<f32>()
            / (scores.len() - scores.len() / 5) as f32;
        robust >= 0.62
            && scores.iter().filter(|&&v| v >= 0.45).count() as f32 / scores.len() as f32 >= 0.75
    }
}

impl SpectralTemplates {
    pub fn open(
        path: &Path,
        expected_resource: &str,
        expected_revision: &str,
        fingerprint: &str,
    ) -> Result<Self> {
        let metadata: Json = serde_json::from_slice(&std::fs::read(path)?)
            .with_context(|| format!("parsing spectral template index {}", path.display()))?;
        ensure!(
            metadata["format"].as_str() == Some("police-short-binary-spectrum-v1"),
            "unsupported police spectral template format"
        );
        ensure!(
            metadata["resource_id"].as_str() == Some(expected_resource),
            "police spectral resource identity differs"
        );
        ensure!(
            metadata["audio_revision"].as_str() == Some(expected_revision),
            "police spectral revision differs from track database"
        );
        ensure!(
            metadata["fingerprint"].as_str() == Some(fingerprint),
            "police spectral fingerprint settings differ"
        );
        ensure!(
            metadata["rate"].as_u64() == Some(11_025),
            "unsupported police spectral sample rate"
        );
        let entries_path = template_sibling(path, "entries.npy");
        let packet_path = template_sibling(path, "packets.bin");
        let raw = std::fs::read(&entries_path)?;
        let (_, payload) = npy_payload(&raw)?;
        ensure!(
            payload.len() % 12 == 0,
            "spectral entry table contains a partial row"
        );
        let mut entries = BTreeMap::new();
        for row in payload.chunks_exact(12) {
            let track = u32::from_le_bytes(row[..4].try_into().unwrap());
            let offset = u32::from_le_bytes(row[4..8].try_into().unwrap()) as u64;
            let bytes = u32::from_le_bytes(row[8..12].try_into().unwrap());
            ensure!(
                entries.insert(track, (offset, bytes)).is_none(),
                "duplicate spectral template track"
            );
        }
        ensure!(
            entries.len() as u64 == metadata["tracks"].as_u64().unwrap_or(0),
            "spectral entries do not cover declared tracks"
        );
        ensure!(
            packet_path.is_file()
                && std::fs::metadata(&packet_path)?.len()
                    == metadata["packet_bytes"].as_u64().unwrap_or(0),
            "spectral packet data size differs from template index"
        );
        Ok(Self {
            entries,
            packet_path,
        })
    }

    /// Spectral rescue is intentionally caller-gated to an existing DCT
    /// pending candidate; it cannot discover or introduce a police clip.
    pub fn confirms(&self, track: u32, position: f64, audio: &[f32], rate: u32) -> bool {
        let Some(&(offset, bytes)) = self.entries.get(&track) else {
            return false;
        };
        if bytes == 0 || rate != 11_025 {
            return false;
        }
        let mut file = match File::open(&self.packet_path) {
            Ok(file) => file,
            Err(_) => return false,
        };
        if file.seek(SeekFrom::Start(offset)).is_err() {
            return false;
        }
        let mut compressed = vec![0; bytes as usize];
        if file.read_exact(&mut compressed).is_err() {
            return false;
        }
        if compressed.len() < 9 {
            return false;
        }
        let mut decoder = ZlibDecoder::new(&compressed[9..]);
        let mut raw = compressed[..9].to_vec();
        if decoder.read_to_end(&mut raw).is_err() || validate_spectral_packet(&raw).is_err() {
            return false;
        }
        let samples = u32::from_le_bytes(raw[4..8].try_into().unwrap()) as usize;
        if raw[8] != 2 || samples > 2 * rate as usize || samples < 176 {
            return false;
        }
        let frames = 1 + (samples - 176) / 220;
        let bitmap_len = frames.div_ceil(8);
        let feature_len = match frames.checked_mul(4) {
            Some(v) => v,
            None => return false,
        };
        if raw.len() != 9 + bitmap_len + feature_len {
            return false;
        }
        let bitmap = &raw[9..9 + bitmap_len];
        let reference = &raw[9 + bitmap_len..];
        let views = spectral_features(audio);
        if views.is_empty() {
            return false;
        }
        let elapsed = (position - audio.len() as f64 / f64::from(rate)).max(0.0);
        let first = (elapsed * f64::from(rate) / 220.0).round() as usize;
        let mut compared = 0usize;
        let mut matching = 0u32;
        let mut possible = 0usize;
        for (i, observed) in views.iter().enumerate() {
            let at = first + i;
            if at >= frames {
                break;
            }
            if bitmap[at / 8] & (1 << (at % 8)) == 0 {
                continue;
            }
            possible += 1;
            let expected = u32::from_le_bytes(reference[at * 4..at * 4 + 4].try_into().unwrap());
            let distance = (expected ^ observed).count_ones();
            matching += 32 - distance;
            compared += 1;
        }
        compared >= 8
            && compared * 2 >= possible
            && matching as f32 / (compared * 32) as f32 >= 0.82
    }

    pub fn validate_packet(&self, track: u32) -> Result<bool> {
        let Some(&(offset, bytes)) = self.entries.get(&track) else {
            return Ok(false);
        };
        let mut file = File::open(&self.packet_path)?;
        file.seek(SeekFrom::Start(offset))?;
        let mut compressed = vec![0; bytes as usize];
        file.read_exact(&mut compressed)?;
        ensure!(compressed.len() >= 9, "truncated spectral packet header");
        let mut decoder = ZlibDecoder::new(&compressed[9..]);
        let mut raw = compressed[..9].to_vec();
        decoder.read_to_end(&mut raw)?;
        validate_spectral_packet(&raw)?;
        Ok(true)
    }
}

fn validate_spectral_packet(raw: &[u8]) -> Result<()> {
    ensure!(
        raw.len() >= 9 && &raw[..4] == b"SPF1",
        "invalid spectral template packet header"
    );
    let samples = u32::from_le_bytes(raw[4..8].try_into()?) as usize;
    ensure!(
        raw[8] == 2 && (176..=22_050).contains(&samples),
        "unsupported spectral template parameters"
    );
    let frames = 1 + (samples - 176) / 220;
    let expected = 9 + frames.div_ceil(8) + frames * 4;
    ensure!(
        raw.len() == expected,
        "spectral template packet length mismatch"
    );
    Ok(())
}

fn spectral_features(audio: &[f32]) -> Vec<u32> {
    use rustfft::{FftPlanner, num_complex::Complex32};
    const WIDTH: usize = 176;
    const FFT: usize = 512;
    const HOP: usize = 220;
    if audio.len() < WIDTH {
        return Vec::new();
    }
    let frames = 1 + (audio.len() - WIDTH) / HOP;
    let mut planner = FftPlanner::<f32>::new();
    let fft = planner.plan_fft_forward(FFT);
    let min_mel = (300.0f32 / 650.0).asinh();
    let max_mel = (3500.0f32 / 650.0).asinh();
    let centers = (0..17)
        .map(|i| 650.0 * (min_mel + (max_mel - min_mel) * i as f32 / 16.0).sinh())
        .collect::<Vec<_>>();
    let mut bands = Vec::<[f32; 17]>::with_capacity(frames);
    for frame in 0..frames {
        let mut buffer = vec![Complex32::default(); FFT];
        for i in 0..WIDTH {
            let hann = 0.5 - 0.5 * (std::f32::consts::TAU * i as f32 / (WIDTH - 1) as f32).cos();
            buffer[i].re = audio[frame * HOP + i] * hann;
        }
        fft.process(&mut buffer);
        let mut energy = [0.0f32; 17];
        for band in 0..17 {
            let left = if band == 0 {
                centers[0] - (centers[1] - centers[0])
            } else {
                centers[band - 1]
            };
            let right = if band + 1 == 17 {
                centers[band] + (centers[band] - centers[band - 1])
            } else {
                centers[band + 1]
            };
            let first = ((left.max(220.0) * FFT as f32 / 11_025.0).floor() as usize).max(1);
            let last = ((right.min(3800.0) * FFT as f32 / 11_025.0).ceil() as usize).min(FFT / 2);
            if first >= last {
                energy[band] = 1e-12;
                continue;
            }
            let mut sum = 0.0f32;
            for (bin, value) in buffer.iter().enumerate().take(last).skip(first) {
                let frequency = bin as f32 * 11_025.0 / FFT as f32;
                let weight = if frequency <= centers[band] {
                    (frequency - left) / (centers[band] - left).max(1e-6)
                } else {
                    (right - frequency) / (right - centers[band]).max(1e-6)
                };
                sum += value.norm_sqr() * weight.max(0.0);
            }
            energy[band] = sum.max(1e-12);
        }
        let peak = energy.iter().copied().fold(0.0f32, f32::max).max(1e-12);
        energy.iter_mut().for_each(|value| {
            *value = (10.0 * (*value / peak).max(1e-12).log10()).clamp(-44.0, 0.0)
        });
        bands.push(energy);
    }
    let mut result = Vec::with_capacity(frames);
    for frame in 0..frames {
        let mut bits = 0u32;
        for band in 0..16 {
            if bands[frame][band + 1] >= bands[frame][band] {
                bits |= 1 << band;
            }
            if frame > 0 && bands[frame][band] >= bands[frame - 1][band] {
                bits |= 1 << (16 + band);
            }
        }
        result.push(bits);
    }
    result
}

fn decode_dct_packet(raw: &[u8]) -> Result<DctPacket> {
    ensure!(
        raw.len() >= 20 && &raw[..4] == b"WVT1",
        "invalid DCT template packet header"
    );
    let kind = raw[4];
    let levels = raw[5];
    let width = u16::from_le_bytes(raw[6..8].try_into()?) as usize;
    let samples = u32::from_le_bytes(raw[8..12].try_into()?) as usize;
    let blocks = u32::from_le_bytes(raw[12..16].try_into()?) as usize;
    let keep = u16::from_le_bytes(raw[16..18].try_into()?) as usize;
    let bits = u16::from_le_bytes(raw[18..20].try_into()?) as usize;
    ensure!(
        kind == 0 && levels == 4 && bits == 4 && matches!(width, 176 | 352),
        "unsupported DCT packet parameters"
    );
    ensure!(
        blocks <= samples / width + 1 && keep > 0 && keep <= width,
        "invalid DCT packet dimensions"
    );
    ensure!(
        width != 176 || keep == width,
        "dense DCT template must retain every coefficient"
    );
    let mut cursor = 20usize;
    let norms = read_half_array(raw, &mut cursor, blocks)?;
    let scales = read_half_array(raw, &mut cursor, blocks)?;
    ensure!(
        norms
            .iter()
            .chain(&scales)
            .all(|value| value.is_finite() && *value >= 0.0),
        "DCT template contains invalid normalization values"
    );
    let sparse = width == 352;
    let positions: Vec<usize> = if sparse {
        unpack_bits(raw, &mut cursor, blocks * keep, 9)?
            .into_iter()
            .map(usize::from)
            .collect()
    } else {
        (0..blocks).flat_map(|_| 0..keep).collect()
    };
    let q = unpack_bits(raw, &mut cursor, blocks * keep, 4)?;
    ensure!(cursor <= raw.len(), "truncated DCT packet payload");
    let mut all_positions = Vec::with_capacity(blocks);
    let mut all_values = Vec::with_capacity(blocks);
    for block in 0..blocks {
        let mut p = Vec::with_capacity(keep);
        let mut v = Vec::with_capacity(keep);
        for item in 0..keep {
            let index = block * keep + item;
            let position = if sparse {
                positions[index] as usize
            } else {
                item
            };
            ensure!(
                position < width,
                "DCT coefficient position exceeds block width"
            );
            let quantized = q[index] as i32;
            let signed = if quantized <= 14 { quantized - 7 } else { 0 };
            p.push(position);
            v.push(signed as f32 * scales[block]);
        }
        let norm = norms[block].max(1e-8);
        v.iter_mut().for_each(|value| *value /= norm);
        all_positions.push(p);
        all_values.push(v);
    }
    Ok(DctPacket {
        width,
        samples,
        positions: all_positions,
        values: all_values,
    })
}

fn read_half_array(raw: &[u8], cursor: &mut usize, count: usize) -> Result<Vec<f32>> {
    let end = cursor
        .checked_add(count * 2)
        .context("DCT packet length overflow")?;
    ensure!(end <= raw.len(), "truncated DCT packet scales");
    let values = raw[*cursor..end]
        .chunks_exact(2)
        .map(|b| half_to_f32(u16::from_le_bytes([b[0], b[1]])))
        .collect();
    *cursor = end;
    Ok(values)
}

fn unpack_bits(raw: &[u8], cursor: &mut usize, count: usize, width: usize) -> Result<Vec<u16>> {
    let total_bits = count.checked_mul(width).context("DCT bit count overflow")?;
    let bytes = total_bits.div_ceil(8);
    let end = cursor
        .checked_add(bytes)
        .context("DCT payload length overflow")?;
    ensure!(end <= raw.len(), "truncated packed DCT data");
    let mut values = Vec::with_capacity(count);
    let mut bit = 0usize;
    for _ in 0..count {
        let mut value = 0u16;
        for shift in 0..width {
            let at = bit + shift;
            value |= u16::from((raw[*cursor + at / 8] >> (at % 8)) & 1) << shift;
        }
        values.push(value);
        bit += width;
    }
    *cursor = end;
    Ok(values)
}

fn half_to_f32(value: u16) -> f32 {
    let sign = u32::from(value & 0x8000) << 16;
    let exp = (value >> 10) & 0x1f;
    let fraction = u32::from(value & 0x03ff);
    let bits = match exp {
        0 if fraction == 0 => sign,
        0 => {
            let mut f = fraction;
            let mut e = -14i32;
            while f & 0x400 == 0 {
                f <<= 1;
                e -= 1;
            }
            sign | (((e + 127) as u32) << 23) | ((f & 0x3ff) << 13)
        }
        31 => sign | 0x7f80_0000 | (fraction << 13),
        _ => sign | (u32::from(exp + (127 - 15)) << 23) | (fraction << 13),
    };
    f32::from_bits(bits)
}

fn dct(samples: &[f32]) -> Vec<f32> {
    let n = samples.len();
    static BASIS: OnceLock<BTreeMap<usize, Vec<f32>>> = OnceLock::new();
    let cache =
        BASIS.get_or_init(|| BTreeMap::from([(176, dct_basis(176)), (352, dct_basis(352))]));
    let Some(basis) = cache.get(&n) else {
        return Vec::new();
    };
    (0..n)
        .map(|k| {
            samples
                .iter()
                .enumerate()
                .map(|(i, sample)| sample * basis[k * n + i])
                .sum()
        })
        .collect()
}

fn dct_basis(n: usize) -> Vec<f32> {
    let mut matrix = vec![0.0; n * n];
    for k in 0..n {
        let norm = if k == 0 {
            (1.0 / n as f32).sqrt()
        } else {
            (2.0 / n as f32).sqrt()
        };
        for i in 0..n {
            matrix[k * n + i] =
                norm * (std::f32::consts::PI / n as f32 * (i as f32 + 0.5) * k as f32).cos();
        }
    }
    matrix
}

fn dct_filter(samples: &[f32]) -> Vec<f32> {
    let mut band = butter_bandpass_causal(samples, 11_025.0, 300.0, 3500.0);
    let mut previous = 0.0;
    for sample in &mut band {
        let current = *sample;
        *sample = current - 0.9 * previous;
        previous = current;
    }
    band
}

fn butter_bandpass_causal(input: &[f32], rate: f32, low: f32, high: f32) -> Vec<f32> {
    butter_bandpass_order(input, rate, low, high, 4)
}

fn butter_bandpass_order(input: &[f32], rate: f32, low: f32, high: f32, order: usize) -> Vec<f32> {
    if input.is_empty() {
        return Vec::new();
    }
    let fs = rate as f64;
    let warped_low = 2.0 * fs * (std::f64::consts::PI * f64::from(low) / fs).tan();
    let warped_high = 2.0 * fs * (std::f64::consts::PI * f64::from(high) / fs).tan();
    let bandwidth = warped_high - warped_low;
    let center = (warped_low * warped_high).sqrt();
    let mut poles = Vec::with_capacity(order * 2);
    for k in 0..order {
        let angle = std::f64::consts::PI * (2 * k + order + 1) as f64 / (2 * order) as f64;
        let prototype = Complex32::from_polar(1.0, angle as f32);
        let scaled = prototype * bandwidth as f32;
        let discriminant = scaled * scaled - Complex32::new((4.0 * center * center) as f32, 0.0);
        let root = discriminant.sqrt();
        for analog in [(scaled + root) * 0.5, (scaled - root) * 0.5] {
            let digital = (Complex32::new((2.0 * fs) as f32, 0.0) + analog)
                / (Complex32::new((2.0 * fs) as f32, 0.0) - analog);
            poles.push(digital);
        }
    }
    poles.sort_by(|a, b| a.im.total_cmp(&b.im));
    let mut pairs = Vec::with_capacity(4);
    let mut used = vec![false; poles.len()];
    for i in 0..poles.len() {
        if used[i] {
            continue;
        }
        let partner = (0..poles.len())
            .filter(|&j| j != i && !used[j])
            .min_by(|&a, &b| {
                (poles[a] - poles[i].conj())
                    .norm()
                    .total_cmp(&(poles[b] - poles[i].conj()).norm())
            })
            .unwrap();
        used[i] = true;
        used[partner] = true;
        pairs.push((poles[i], poles[partner]));
    }
    let mut sections = Vec::with_capacity(4);
    for (index, (p1, p2)) in pairs.into_iter().enumerate() {
        let mixed_zeros = order % 2 == 1 && index + 1 == order;
        let zeros_positive = index < order / 2;
        let mut b = if mixed_zeros {
            [1.0, 0.0, -1.0]
        } else if zeros_positive {
            [1.0, -2.0, 1.0]
        } else {
            [1.0, 2.0, 1.0]
        };
        let a = [1.0, -(p1 + p2).re, (p1 * p2).re];
        if index == 0 {
            let omega = std::f32::consts::TAU * (low * high).sqrt() / rate;
            let z = Complex32::from_polar(1.0, -omega);
            let numerator = (Complex32::new(b[0], 0.0) + z * b[1] + z * z * b[2]).norm();
            let denominator = (Complex32::new(a[0], 0.0) + z * a[1] + z * z * a[2]).norm();
            let gain = denominator / numerator.max(1e-20);
            b.iter_mut().for_each(|v| *v *= gain);
        }
        sections.push((b, a));
    }
    let mut output = input.to_vec();
    for (b, a) in sections {
        let (mut x1, mut x2, mut y1, mut y2) = (0.0f32, 0.0f32, 0.0f32, 0.0f32);
        for value in &mut output {
            let x = *value;
            let y = b[0] * x + b[1] * x1 + b[2] * x2 - a[1] * y1 - a[2] * y2;
            x2 = x1;
            x1 = x;
            y2 = y1;
            y1 = y;
            *value = y;
        }
    }
    output
}

fn template_sibling(path: &Path, suffix: &str) -> std::path::PathBuf {
    let file = path.file_name().unwrap_or_default().to_string_lossy();
    let stem = file.strip_suffix("templates.json").unwrap_or(&file);
    path.with_file_name(format!("{stem}{suffix}"))
}

fn npy_payload(bytes: &[u8]) -> Result<(usize, &[u8])> {
    ensure!(
        bytes.len() >= 10 && &bytes[..6] == b"\x93NUMPY",
        "invalid NPY array"
    );
    let (head, start): (usize, usize) = match bytes[6] {
        1 => (u16::from_le_bytes([bytes[8], bytes[9]]) as usize, 10),
        2 | 3 if bytes.len() >= 12 => (u32::from_le_bytes(bytes[8..12].try_into()?) as usize, 12),
        other => anyhow::bail!("unsupported NPY format {other}"),
    };
    let payload = start
        .checked_add(head)
        .context("NPY header length overflow")?;
    ensure!(payload <= bytes.len(), "truncated NPY header");
    let header = std::str::from_utf8(&bytes[start..payload])?;
    ensure!(
        header.contains("False") && !header.contains("True"),
        "object NPY arrays are unsupported"
    );
    Ok((payload, &bytes[payload..]))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn verified_police_effects_update_state_and_reset_clears_it() {
        let row = serde_json::json!({
            "category": "dispatch_central",
            "metadata_status": "verified_event",
            "source_interpretation": {"meaning_zh": "向单位下达命令"},
            "ui_annotation": {
                "review_status": "accepted",
                "native_association_verified": true,
                "speaker_role": "dispatcher",
                "effects": [
                    {"target": "deployment", "operation": "set", "values": {"unit":"6-2-9"}, "qualifiers":{"time_scope":"future"}},
                    {"target": "location", "operation": "set", "values": {"place":"Goose Key"}, "qualifiers":{"time_scope":"current"}}
                ]
            }
        });
        let mut state = PoliceSnapshot::default();
        metadata_snapshot(&row, &mut state);
        assert_eq!(state.summary, "向单位下达命令");
        assert_eq!(state.state["location"]["place"], "Goose Key");
        assert_eq!(state.planned["deployment"]["unit"], "6-2-9");
        apply_reset(&mut state);
        assert!(state.state.is_empty());
        assert!(state.planned.is_empty());
        assert_eq!(state.metadata_status, "reset");
    }

    #[test]
    fn unverified_metadata_does_not_change_police_state() {
        let mut state = PoliceSnapshot {
            summary: "stale clip text".into(),
            ..Default::default()
        };
        state
            .state
            .insert("location".into(), serde_json::json!({"place":"current"}));
        metadata_snapshot(
            &serde_json::json!({"metadata_status":"source_candidate"}),
            &mut state,
        );
        assert!(state.summary.is_empty());
        assert_eq!(state.state["location"]["place"], "current");
    }

    #[test]
    fn template_metadata_sibling_names_match_published_files() {
        assert!(
            template_sibling(Path::new("unified.dct.templates.json"), "entries.npy")
                .ends_with("unified.dct.entries.npy")
        );
    }

    #[test]
    fn dct_filter_keeps_finite_audio_and_energy() {
        let input = (0..11_025)
            .map(|i| (std::f32::consts::TAU * 1000.0 * i as f32 / 11_025.0).sin())
            .collect::<Vec<_>>();
        let output = dct_filter(&input);
        assert_eq!(output.len(), input.len());
        assert!(output.iter().all(|sample| sample.is_finite()));
        assert!(output.iter().map(|sample| sample * sample).sum::<f32>() > 1.0);
    }
}

impl PoliceMetadata {
    pub fn open(path: &Path) -> Result<Self> {
        // Validate the declared metadata identity without materializing its
        // 2.3 GB audio_metadata table. Individual annotations are fetched by
        // the SQLite primary-key index as a track is confirmed.
        let mut db = Database::open(path)?;
        let build = db.table("ui_build_info")?;
        ensure!(
            !build.is_empty(),
            "police metadata build information is empty"
        );
        Ok(Self {
            rows: BTreeMap::new(),
        })
    }

    pub fn get(&mut self, path: &Path, asset_id: &str) -> Result<Option<Json>> {
        if let Some(value) = self.rows.get(asset_id) {
            return Ok(Some(value.clone()));
        }
        let mut db = Database::open(path)?;
        let Some(row) = db.row_by_text_key("audio_metadata", "asset_id", asset_id)? else {
            return Ok(None);
        };
        let raw = text(row.get(2).context("police metadata JSON field missing")?)
            .context("police metadata JSON is not text")?;
        let value: Json = serde_json::from_str(raw)
            .with_context(|| format!("parsing police metadata for {asset_id}"))?;
        // Bound the cache; runtime loop may encounter more than a million
        // dispatch clips during a long session.
        if self.rows.len() >= 512 {
            self.rows.clear();
        }
        self.rows.insert(asset_id.to_owned(), value.clone());
        Ok(Some(value))
    }
}

#[derive(Clone, Debug)]
pub struct PoliceResetTemplate {
    pub event: String,
    low: Vec<f32>,
    high: Vec<f32>,
}

#[derive(Clone, Debug, Default)]
pub struct PoliceResetRecognizer {
    templates: Vec<PoliceResetTemplate>,
    last_reset_at: f64,
}

impl PoliceResetRecognizer {
    pub fn open(path: &Path) -> Result<Self> {
        let mut db = Database::open(path)?;
        let rows = db.table("police_reset_template")?;
        ensure!(rows.len() <= 4, "too many police reset audio templates");
        let mut templates = Vec::with_capacity(rows.len());
        for row in rows {
            ensure!(row.len() >= 9, "invalid police reset template row");
            let rate = integer(&row[2]).context("police reset sample rate is not an integer")?;
            let pcm = blob(&row[3]).context("police reset PCM is not a blob")?;
            let event = text(&row[4]).context("police reset event is not text")?;
            ensure!(rate == 2400, "unsupported police reset sample rate {rate}");
            ensure!(
                matches!(event, "wasted" | "busted"),
                "unsupported police reset event"
            );
            ensure!(
                pcm.len() >= 2400 * 3 / 2 * 4 && pcm.len() <= 2400 * 8 * 4 && pcm.len() % 4 == 0,
                "invalid police reset PCM length"
            );
            let samples = pcm
                .chunks_exact(4)
                .map(|bytes| f32::from_le_bytes(bytes.try_into().unwrap()))
                .collect::<Vec<_>>();
            ensure!(
                samples
                    .iter()
                    .all(|sample| sample.is_finite() && sample.abs() <= 1.0),
                "police reset PCM contains invalid samples"
            );
            templates.push(PoliceResetTemplate {
                event: event.to_owned(),
                low: bandpass_zero_phase(&samples, 2400.0, 110.0, 220.0),
                high: bandpass_zero_phase(&samples, 2400.0, 185.0, 350.0),
            });
        }
        ensure!(
            !templates.is_empty(),
            "police reset audio database has no templates"
        );
        Ok(Self {
            templates,
            last_reset_at: f64::NEG_INFINITY,
        })
    }

    /// Detect one of Veyra's reviewed wasted/busted tails in recent audio.
    /// Both the low dispatch band and its confirmation band must agree.
    pub fn observe(&mut self, audio: &[f32], rate: u32, end: f64) -> Option<String> {
        if end - self.last_reset_at < 2.0 || audio.len() < rate as usize * 2 {
            return None;
        }
        let recent = &audio[audio.len().saturating_sub((rate as f32 * 2.8) as usize)..];
        let resampled = resample(recent, rate, 2400);
        let low = bandpass_zero_phase(&resampled, 2400.0, 110.0, 220.0);
        let high = bandpass_zero_phase(&resampled, 2400.0, 185.0, 350.0);
        for template in &self.templates {
            let (score, first_half, second_half, second_band) =
                best_correlation(&low, &high, &template.low, &template.high);
            if score >= 0.74 && first_half >= 0.72 && second_half >= 0.72 && second_band >= 0.60 {
                self.last_reset_at = end;
                return Some(template.event.clone());
            }
        }
        None
    }
}

pub fn metadata_snapshot(metadata: &Json, state: &mut PoliceSnapshot) {
    let status = metadata
        .get("metadata_status")
        .and_then(Json::as_str)
        .unwrap_or("");
    state.category = metadata
        .get("category")
        .and_then(Json::as_str)
        .unwrap_or("")
        .to_owned();
    state.metadata_status = status.to_owned();
    state.speaker_role.clear();
    state.summary.clear();
    if status != "verified_event" {
        return;
    }
    let annotation = &metadata["ui_annotation"];
    if annotation["review_status"].as_str() != Some("accepted")
        || annotation["native_association_verified"].as_bool() != Some(true)
    {
        return;
    }
    state.speaker_role = annotation["speaker_role"].as_str().unwrap_or("").to_owned();
    state.summary = metadata["source_interpretation"]["meaning_zh"]
        .as_str()
        .unwrap_or("")
        .to_owned();
    if let Some(effects) = annotation["effects"].as_array() {
        for effect in effects {
            let target = effect["target"].as_str().unwrap_or("");
            if target.is_empty() {
                continue;
            }
            let time_scope = effect["qualifiers"]["time_scope"]
                .as_str()
                .unwrap_or("current");
            let destination = if time_scope == "future" {
                &mut state.planned
            } else {
                &mut state.state
            };
            apply_effect(destination, target, effect);
        }
    }
}

fn apply_effect(destination: &mut BTreeMap<String, Json>, target: &str, effect: &Json) {
    let operation = effect["operation"].as_str().unwrap_or("set");
    if matches!(operation, "clear" | "remove" | "unset") {
        destination.remove(target);
        return;
    }
    let values = effect.get("values").cloned().unwrap_or(Json::Null);
    if operation == "replace" || !destination.contains_key(target) {
        destination.insert(target.to_owned(), values);
    } else if let (Some(old), Some(new)) = (
        destination.get_mut(target).and_then(Json::as_object_mut),
        values.as_object(),
    ) {
        for (key, value) in new {
            old.insert(key.clone(), value.clone());
        }
    } else {
        destination.insert(target.to_owned(), values);
    }
}

pub fn apply_reset(state: &mut PoliceSnapshot) {
    state.state.clear();
    state.planned.clear();
    state.summary.clear();
    state.speaker_role.clear();
    state.metadata_status = "reset".to_owned();
}

fn resample(samples: &[f32], input_rate: u32, output_rate: u32) -> Vec<f32> {
    if samples.is_empty() {
        return Vec::new();
    }
    let length =
        ((samples.len() as u64 * u64::from(output_rate)) / u64::from(input_rate)).max(1) as usize;
    (0..length)
        .map(|i| {
            let x = i as f64 * f64::from(input_rate) / f64::from(output_rate);
            let left = (x.floor() as usize).min(samples.len() - 1);
            let right = (left + 1).min(samples.len() - 1);
            let t = (x - left as f64) as f32;
            samples[left] + (samples[right] - samples[left]) * t
        })
        .collect()
}

// Windowed-sinc bandpass, applied forward/backward to approximate the
// zero-phase SOS filtering used by the source runtime.
fn bandpass_zero_phase(input: &[f32], rate: f32, low: f32, high: f32) -> Vec<f32> {
    if input.len() < 8 {
        return input.to_vec();
    }
    let mut once = butter_bandpass_order(input, rate, low, high, 3);
    once.reverse();
    let mut twice = butter_bandpass_order(&once, rate, low, high, 3);
    twice.reverse();
    twice
}

fn best_correlation(
    low: &[f32],
    high: &[f32],
    low_ref: &[f32],
    high_ref: &[f32],
) -> (f32, f32, f32, f32) {
    let overlap = low
        .len()
        .min(high.len())
        .min(low_ref.len())
        .min(high_ref.len());
    if overlap < 2400 {
        return (0.0, 0.0, 0.0, 0.0);
    }
    let half = overlap / 2;
    let mut best = (0.0, 0.0, 0.0, 0.0);
    let mut best_score = 0.0f32;
    for ref_start in (0..=low_ref.len().saturating_sub(overlap)).step_by(1200) {
        for audio_start in (0..=low.len().saturating_sub(overlap)).step_by(1200) {
            let (score, _) = normalized_dot(
                &low[audio_start..audio_start + overlap],
                &low_ref[ref_start..ref_start + overlap],
            );
            if score <= best_score {
                continue;
            }
            let (first, _) = normalized_dot(
                &low[audio_start..audio_start + half],
                &low_ref[ref_start..ref_start + half],
            );
            let (second, _) = normalized_dot(
                &low[audio_start + half..audio_start + overlap],
                &low_ref[ref_start + half..ref_start + overlap],
            );
            let (band, _) = normalized_dot(
                &high[audio_start..audio_start + overlap],
                &high_ref[ref_start..ref_start + overlap],
            );
            best = (score, first, second, band);
            best_score = score;
        }
    }
    best
}

fn normalized_dot(a: &[f32], b: &[f32]) -> (f32, f32) {
    let mean_a = a.iter().sum::<f32>() / a.len() as f32;
    let mean_b = b.iter().sum::<f32>() / b.len() as f32;
    let mut dot = 0.0;
    let mut aa = 0.0;
    let mut bb = 0.0;
    for (&x, &y) in a.iter().zip(b) {
        let x = x - mean_a;
        let y = y - mean_b;
        dot += x * y;
        aa += x * x;
        bb += y * y;
    }
    let score = if aa <= 1e-12 || bb <= 1e-12 {
        0.0
    } else {
        (dot / (aa * bb).sqrt()).max(0.0)
    };
    (score, score)
}
