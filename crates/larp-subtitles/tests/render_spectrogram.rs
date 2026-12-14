//! Render a captured WAV as a 24-bit BMP spectrogram so the content can be
//! identified by eye. Ignored by default.
//!
//!   GAMESUB_WAV   input WAV (11025 Hz, any channel count)
//!   GAMESUB_BMP   output path (default F:/sub_dump_spec.bmp)

use std::io::Write;
use std::path::Path;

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

fn fft(re: &mut [f32], im: &mut [f32]) {
    let n = re.len();
    let mut j = 0usize;
    for i in 1..n {
        let mut bit = n >> 1;
        while j & bit != 0 {
            j ^= bit;
            bit >>= 1;
        }
        j |= bit;
        if i < j {
            re.swap(i, j);
            im.swap(i, j);
        }
    }
    let mut len = 2;
    while len <= n {
        let angle = -std::f64::consts::TAU / len as f64;
        let (wr, wi) = (angle.cos() as f32, angle.sin() as f32);
        let mut i = 0;
        while i < n {
            let (mut cr, mut ci) = (1.0f32, 0.0f32);
            for k in 0..len / 2 {
                let (ur, ui) = (re[i + k], im[i + k]);
                let (vr, vi) = (
                    re[i + k + len / 2] * cr - im[i + k + len / 2] * ci,
                    re[i + k + len / 2] * ci + im[i + k + len / 2] * cr,
                );
                re[i + k] = ur + vr;
                im[i + k] = ui + vi;
                re[i + k + len / 2] = ur - vr;
                im[i + k + len / 2] = ui - vi;
                let nr = cr * wr - ci * wi;
                ci = cr * wi + ci * wr;
                cr = nr;
            }
            i += len;
        }
        len <<= 1;
    }
}

fn write_bmp(path: &Path, width: usize, height: usize, rgb: &[u8]) {
    let row = (width * 3 + 3) & !3;
    let size = 54 + row * height;
    let mut out = Vec::with_capacity(size);
    out.extend_from_slice(b"BM");
    out.extend_from_slice(&(size as u32).to_le_bytes());
    out.extend_from_slice(&0u32.to_le_bytes());
    out.extend_from_slice(&54u32.to_le_bytes());
    out.extend_from_slice(&40u32.to_le_bytes());
    out.extend_from_slice(&(width as i32).to_le_bytes());
    out.extend_from_slice(&(height as i32).to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes());
    out.extend_from_slice(&24u16.to_le_bytes());
    out.extend_from_slice(&0u32.to_le_bytes());
    out.extend_from_slice(&((row * height) as u32).to_le_bytes());
    out.extend_from_slice(&2835i32.to_le_bytes());
    out.extend_from_slice(&2835i32.to_le_bytes());
    out.extend_from_slice(&0u32.to_le_bytes());
    out.extend_from_slice(&0u32.to_le_bytes());
    for y in (0..height).rev() {
        let mut written = 0;
        for x in 0..width {
            let i = (y * width + x) * 3;
            out.extend_from_slice(&[rgb[i + 2], rgb[i + 1], rgb[i]]);
            written += 3;
        }
        while written < row {
            out.push(0);
            written += 1;
        }
    }
    let mut file = std::fs::File::create(path).expect("create bmp");
    file.write_all(&out).expect("write bmp");
}

#[test]
#[ignore = "diagnostic"]
fn render_spectrogram() {
    let wav = std::env::var("GAMESUB_WAV").unwrap_or_else(|_| "F:/sub_dump_fixed.wav".into());
    let out = std::env::var("GAMESUB_BMP").unwrap_or_else(|_| "F:/sub_dump_spec.bmp".into());
    let (samples, channels, rate) = read_wav(Path::new(&wav));
    let frames = samples.len() / channels;
    let mono = (0..frames)
        .map(|i| (0..channels).map(|c| samples[i * channels + c]).sum::<f32>() / channels as f32)
        .collect::<Vec<_>>();

    const FFT: usize = 1024;
    const BINS: usize = 256;
    let cols = 1200usize;
    let rows = BINS;
    let hop = (mono.len().saturating_sub(FFT) / cols).max(1);
    let mut db = vec![vec![-100.0f32; cols]; rows];
    let mut peak = -200.0f32;
    let window: Vec<f32> = (0..FFT)
        .map(|i| 0.5 - 0.5 * (std::f32::consts::TAU * i as f32 / FFT as f32).cos())
        .collect();
    for col in 0..cols {
        let start = col * hop;
        if start + FFT > mono.len() {
            break;
        }
        let mut re = vec![0.0f32; FFT];
        let mut im = vec![0.0f32; FFT];
        for i in 0..FFT {
            re[i] = mono[start + i] * window[i];
        }
        fft(&mut re, &mut im);
        for bin in 0..rows {
            let m = (re[bin] * re[bin] + im[bin] * im[bin]).sqrt();
            let v = 20.0 * m.max(1e-9).log10();
            db[bin][col] = v;
            peak = peak.max(v);
        }
    }
    let floor = peak - 70.0;
    let mut rgb = vec![0u8; cols * rows * 3];
    for bin in 0..rows {
        for col in 0..cols {
            let t = ((db[bin][col] - floor) / 70.0).clamp(0.0, 1.0);
            // Low bins at the bottom of the image.
            let y = rows - 1 - bin;
            let i = (y * cols + col) * 3;
            rgb[i] = (255.0 * t.powf(0.6)) as u8;
            rgb[i + 1] = (255.0 * (t * 1.6 - 0.3).clamp(0.0, 1.0)) as u8;
            rgb[i + 2] = (255.0 * (t * 3.0 - 2.0).clamp(0.0, 1.0)) as u8;
        }
    }
    write_bmp(Path::new(&out), cols, rows, &rgb);
    println!(
        "wrote {out}: {} s, {rate} Hz, hop {} samples ({:.3} s/col), {} Hz/bin up to {} Hz, peak {peak:.1} dB",
        frames as f64 / rate as f64,
        hop,
        hop as f64 / rate as f64,
        rate as usize / FFT,
        rows * rate as usize / FFT
    );
}
