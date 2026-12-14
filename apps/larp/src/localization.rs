use std::{
    collections::VecDeque,
    path::Path,
    sync::{
        Arc, Condvar, Mutex,
        atomic::{AtomicBool, Ordering},
    },
    thread::{self, JoinHandle},
    time::{Duration, Instant},
};

use anyhow::{Context, Result};

use larp_gpu::overlay::{
    LyricsStyle, SPEAKER_AIR, SPEAKER_MUSIC, SPEAKER_PASSERBY, SPEAKER_POLICE, SPEAKER_RADIO,
    SPEAKER_SWAT, SubtitleBlock, SubtitleSpan, SubtitleZone, TextAlign, game_subtitle_look,
    speaker_color,
};

const RATE: u32 = 11_025;

/// Streams captured target-rate audio to a 16-bit stereo WAV so a run can be
/// replayed offline against the same resource pack. Enabled by
/// `LARP_SUBTITLE_DUMP=<path>`; capped so a long session cannot fill a disk.
/// The header is refreshed about once a second, so a hard kill still leaves a
/// readable file instead of an all-zero header.
struct WavDump {
    file: std::fs::File,
    written: u64,
    limit: u64,
    since_header: u64,
}

impl WavDump {
    fn open(path: &Path) -> std::io::Result<Self> {
        use std::io::Write;
        let mut file = std::fs::File::create(path)?;
        file.write_all(&Self::header(0))?;
        Ok(Self {
            file,
            written: 0,
            limit: u64::from(RATE) * 2 * 300,
            since_header: 0,
        })
    }

    fn header(data_bytes: u32) -> [u8; 44] {
        let mut header = [0u8; 44];
        header[0..4].copy_from_slice(b"RIFF");
        header[4..8].copy_from_slice(&(36 + data_bytes).to_le_bytes());
        header[8..12].copy_from_slice(b"WAVE");
        header[12..16].copy_from_slice(b"fmt ");
        header[16..20].copy_from_slice(&16u32.to_le_bytes());
        header[20..22].copy_from_slice(&1u16.to_le_bytes());
        header[22..24].copy_from_slice(&2u16.to_le_bytes());
        header[24..28].copy_from_slice(&RATE.to_le_bytes());
        header[28..32].copy_from_slice(&(RATE * 4).to_le_bytes());
        header[32..34].copy_from_slice(&4u16.to_le_bytes());
        header[34..36].copy_from_slice(&16u16.to_le_bytes());
        header[36..40].copy_from_slice(b"data");
        header[40..44].copy_from_slice(&data_bytes.to_le_bytes());
        header
    }

    fn write(&mut self, sample: f32) {
        use std::io::Write;
        if self.written >= self.limit {
            return;
        }
        let value = (sample.clamp(-1.0, 1.0) * 32_767.0) as i16;
        let _ = self.file.write_all(&value.to_le_bytes());
        self.written += 1;
        self.since_header += 1;
        // Refresh sizes once per second of stereo audio.
        if self.since_header >= u64::from(RATE) * 2 {
            self.since_header = 0;
            self.refresh_header();
        }
    }

    fn refresh_header(&mut self) {
        use std::io::{Seek, SeekFrom, Write};
        let data_bytes = (self.written * 2) as u32;
        let position = self.file.stream_position().unwrap_or(44);
        if self.file.seek(SeekFrom::Start(0)).is_ok() {
            let _ = self.file.write_all(&Self::header(data_bytes));
            let _ = self.file.seek(SeekFrom::Start(position));
        }
    }

    fn finish(mut self) {
        self.refresh_header();
        use std::io::Write;
        let _ = self.file.flush();
    }
}

/// Where game audio is captured. `process` taps this process's own WASAPI
/// loopback; `device` taps the default render endpoint (system mix), which
/// is what Veyra uses with a virtual speaker such as VB-CABLE.
#[derive(Clone, Copy, PartialEq, Eq)]
enum CaptureSource {
    Process,
    Device,
}

impl CaptureSource {
    fn from_env() -> Self {
        // Veyra taps the system mix at the default render endpoint. That
        // source reports a real mix format, unlike this game's process
        // loopback which returns E_NOTIMPL on the current Windows build and
        // forces a guessed 48 kHz. Default to the device tap; set
        // LARP_SUBTITLE_CAPTURE=process to restore the per-process tap.
        match std::env::var("LARP_SUBTITLE_CAPTURE")
            .unwrap_or_default()
            .trim()
            .to_ascii_lowercase()
            .as_str()
        {
            "process" | "app" | "self" => Self::Process,
            _ => Self::Device,
        }
    }

    fn label(self) -> &'static str {
        match self {
            Self::Process => "process loopback",
            Self::Device => "default device loopback (system mix)",
        }
    }
}

/// Kaiser-windowed polyphase resampler, matching the default filter Veyra's
/// `scipy.signal.resample_poly` uses to bring the game mix to 11.025 kHz.
/// WASAPI's own conversion to 11.025 kHz uses a different filter; the
/// landmark hashes then come from a slightly different spectrum and true
/// matches collapse to random-collision vote counts.
struct PolyphaseResampler {
    up: usize,
    down: usize,
    taps: Vec<f32>,
    half: i64,
    channels: usize,
    history: VecDeque<f32>,
    base: u64,
    next_out: u64,
}

fn gcd(a: u32, b: u32) -> u32 {
    let (mut a, mut b) = (a, b);
    while b != 0 {
        (a, b) = (b, a % b);
    }
    a.max(1)
}

fn i0(x: f64) -> f64 {
    let mut sum = 1.0;
    let mut term = 1.0;
    for k in 1..40 {
        term *= (x / 2.0 / k as f64).powi(2);
        sum += term;
    }
    sum
}

impl PolyphaseResampler {
    fn new(from: u32, to: u32, channels: usize) -> Self {
        let g = gcd(from, to) as usize;
        let up = to as usize / g;
        let down = from as usize / g;
        let max_rate = up.max(down);
        // scipy's default: 10 * max(up, down) taps on each side of centre.
        let taps_count = 20 * max_rate + 1;
        let half = (taps_count / 2) as i64;
        let cutoff = 1.0 / max_rate as f64;
        let norm = i0(5.0);
        let taps = (0..taps_count)
            .map(|i| {
                let x = i as i64 - half;
                let sinc = if x == 0 {
                    2.0 * cutoff
                } else {
                    (std::f64::consts::PI * 2.0 * cutoff * x as f64).sin()
                        / (std::f64::consts::PI * x as f64)
                };
                let edge = 2.0 * i as f64 / (taps_count - 1) as f64 - 1.0;
                let window = i0(5.0 * (1.0 - edge * edge).max(0.0).sqrt()) / norm;
                (up as f64 * sinc * window) as f32
            })
            .collect();
        Self {
            up,
            down,
            taps,
            half,
            channels,
            history: VecDeque::new(),
            base: 0,
            next_out: 0,
        }
    }

    /// Consume one native-rate interleaved frame, returning all target-rate
    /// frames now fully covered by the filter's history.
    fn push(&mut self, frame: &[f32]) -> Vec<f32> {
        self.history.extend(frame.iter().copied());
        let mut out = Vec::new();
        let up = self.up as i64;
        let down = self.down as i64;
        loop {
            let center = self.next_out as i64 * down;
            let q_min = center - self.half;
            let q_max = center + self.half;
            let last_input = q_max.div_euclid(up);
            if last_input + 1
                > self.base as i64 + (self.history.len() / self.channels) as i64
            {
                break;
            }
            let mut acc = vec![0.0f32; self.channels];
            // Only multiples of `up` carry a source sample in the upsampled
            // stream; every other position is a zero we can skip.
            let mut q = q_min + (-q_min).rem_euclid(up);
            while q <= q_max {
                let j = q.div_euclid(up);
                let tap = self.taps[(q - q_min) as usize];
                if j >= 0 {
                    let at = ((j as u64 - self.base) as usize) * self.channels;
                    for (c, value) in acc.iter_mut().enumerate() {
                        if let Some(sample) = self.history.get(at + c) {
                            *value += *sample * tap;
                        }
                    }
                }
                q += up;
            }
            out.extend_from_slice(&acc);
            self.next_out += 1;
            let next_center = self.next_out as i64 * down;
            let keep_from = (next_center - self.half).div_euclid(up).max(0) as u64;
            while self.base < keep_from {
                for _ in 0..self.channels {
                    self.history.pop_front();
                }
                self.base += 1;
            }
        }
        out
    }
}

/// A process-loopback client can refuse `GetMixFormat`. Its audio is still
/// rendered at the default endpoint's rate, so that endpoint is the fallback.
fn default_render_format() -> Option<wasapi::WaveFormat> {
    let enumerator = wasapi::DeviceEnumerator::new().ok()?;
    let device = enumerator
        .get_default_device(wasapi::Direction::Render)
        .ok()?;
    let format = device.get_device_format().ok()?;
    ((6_000..=192_000).contains(&format.get_samplespersec())
        && format.get_nchannels() > 0)
    .then_some(format)
}

/// Target-rate audio handed from the WASAPI thread to the matcher thread.
/// `dropped` only grows if the matcher falls far behind; the queue is bounded
/// so a stall cannot exhaust memory.
#[derive(Default)]
struct AudioQueue {
    samples: VecDeque<f32>,
    finished: bool,
    dropped_frames: u64,
    level_sum: f64,
    level_peak: f32,
    level_count: u64,
    packets: u64,
}

/// Thirty seconds of target-rate stereo: far more slack than the matcher
/// needs while still bounding memory.
const QUEUE_LIMIT_FRAMES: usize = RATE as usize * 30;

pub struct SubtitleCapture {
    stop: Arc<AtomicBool>,
    worker: Option<JoinHandle<()>>,
    capture: Option<JoinHandle<()>>,
}

impl SubtitleCapture {
    pub fn start(root: &Path, language: &str) -> Result<Option<Self>> {
        if !root.join("resources.json").is_file() {
            println!(
                "subtitles      off; no data pack at {} (expected resources.json)",
                root.display()
            );
            tracing::info!(path = %root.display(), "LocalizationPlus data not installed; game subtitles are off");
            return Ok(None);
        }
        anyhow::ensure!(
            matches!(language, "zh-Hans" | "zh-Hant"),
            "subtitle language must be zh-Hans or zh-Hant (F10 Subtitle language / LARP_SUBTITLE_LANGUAGE)"
        );
        let engine = larp_subtitles::SubtitleEngine::open(root, language).with_context(|| {
            format!("loading LocalizationPlus resources from {}", root.display())
        })?;
        let window_seconds = engine.capture_window_seconds();
        let warmup_seconds = engine.capture_warmup_seconds();
        let step_seconds = engine.capture_step_seconds();
        let channels = engine.channels().collect::<Vec<_>>().join(", ");
        let source = CaptureSource::from_env();
        let stop = Arc::new(AtomicBool::new(false));
        let queue = Arc::new((Mutex::new(AudioQueue::default()), Condvar::new()));

        // Matching is tens of milliseconds per step and cannot share a thread
        // with WASAPI: a blocked capture thread stops draining the loopback
        // buffer, the engine drops packets, and the audio that survives is a
        // spliced, faster-than-life version that no fingerprint can match.
        let capture_stop = stop.clone();
        let capture_queue = queue.clone();
        let capture = thread::Builder::new()
            .name("larp-subtitle-capture".into())
            .spawn(move || {
                if let Err(error) = capture_loop(source, capture_queue, capture_stop) {
                    println!("subtitles      capture stopped: {error}");
                    tracing::warn!(%error, "LocalizationPlus audio capture stopped");
                }
            })
            .context("starting LocalizationPlus capture thread")?;

        let thread_stop = stop.clone();
        let worker = thread::Builder::new()
            .name("larp-subtitles".into())
            .spawn(move || {
                if let Err(error) = match_loop(
                    engine,
                    window_seconds,
                    warmup_seconds,
                    step_seconds,
                    queue,
                    thread_stop,
                ) {
                    println!("subtitles      matcher stopped: {error}");
                    tracing::warn!(%error, "LocalizationPlus matcher stopped");
                    larp_gpu::overlay::clear_game_subtitle_zone(SubtitleZone::Bottom);
                    larp_gpu::overlay::clear_game_subtitle_zone(SubtitleZone::Top);
                    larp_gpu::overlay::clear_game_subtitle_zone(SubtitleZone::LyricsLeft);
                    larp_gpu::overlay::clear_game_subtitle_zone(SubtitleZone::LyricsRight);
                }
            })
            .context("starting LocalizationPlus matcher thread")?;
        println!(
            "subtitles      enabled ({}) via {}: {} [{}]",
            language,
            source.label(),
            root.display(),
            channels
        );
        tracing::info!(%channels, "LocalizationPlus enabled with native Rust matching");
        Ok(Some(Self {
            stop,
            worker: Some(worker),
            capture: Some(capture),
        }))
    }

    pub fn stop(&mut self) {
        if self.worker.is_none() {
            return;
        }
        self.stop.store(true, Ordering::Release);
        if let Some(worker) = self.worker.take() {
            let _ = worker.join();
        }
        if let Some(capture) = self.capture.take() {
            let _ = capture.join();
        }
        larp_gpu::overlay::clear_game_subtitle_zone(SubtitleZone::Bottom);
                    larp_gpu::overlay::clear_game_subtitle_zone(SubtitleZone::Top);
                    larp_gpu::overlay::clear_game_subtitle_zone(SubtitleZone::LyricsLeft);
                    larp_gpu::overlay::clear_game_subtitle_zone(SubtitleZone::LyricsRight);
        println!("subtitles      capture stopped");
    }
}

impl Drop for SubtitleCapture {
    fn drop(&mut self) {
        self.stop();
    }
}

fn capture_loop(
    source: CaptureSource,
    queue: Arc<(Mutex<AudioQueue>, Condvar)>,
    stop: Arc<AtomicBool>,
) -> Result<()> {
    use wasapi::{
        AudioClient, DeviceEnumerator, Direction, SampleType, StreamMode, WaveFormat,
        initialize_mta,
    };

    initialize_mta()
        .ok()
        .context("initializing WASAPI COM apartment")?;
    let mut client = match source {
        // include_tree=true: the title may render audio through a child
        // process or a separate session; excluding it yields a silent tap.
        CaptureSource::Process => {
            AudioClient::new_application_loopback_client(std::process::id(), true)
                .context("opening game-process audio loopback")?
        }
        // Device loopback taps the system mix, like Veyra's virtual speaker.
        // Route the game's sound to this endpoint (e.g. VB-CABLE) to use it.
        CaptureSource::Device => {
            let enumerator =
                DeviceEnumerator::new().context("creating WASAPI device enumerator")?;
            let device = enumerator
                .get_default_device(Direction::Render)
                .context("getting default render device for loopback")?;
            if let Ok(fmt) = device.get_device_format() {
                println!(
                    "subtitles      device native format: {} Hz, {} ch, {} bits",
                    fmt.get_samplespersec(),
                    fmt.get_nchannels(),
                    fmt.get_bitspersample()
                );
            }
            drop(device);
            AudioClient::new_default_device_client(Direction::Render)
                .context("opening default device loopback")?
        }
    };
    // Ask WASAPI for the device's native rate and do the 48 kHz -> 11.025 kHz
    // conversion ourselves with Veyra's default Kaiser polyphase filter.
    // Letting WASAPI resample here changes the STFT peaks enough that no
    // landmark candidate clears the matcher's vote threshold.
    let valid = |format: &wasapi::WaveFormat| {
        (6_000..=192_000).contains(&format.get_samplespersec()) && format.get_nchannels() > 0
    };
    let fallback_format = || {
        match default_render_format() {
            Some(format) => format,
            None => {
                println!(
                    "subtitles      default render device format unavailable; assuming 48000 Hz"
                );
                WaveFormat::new(32, 32, SampleType::Float, 48_000, 2, None)
            }
        }
    };
    let mix = match client.get_mixformat() {
        Ok(format) if valid(&format) => format,
        Ok(format) => {
            println!(
                "subtitles      loopback mix format is invalid ({} Hz, {} ch); using default render device",
                format.get_samplespersec(),
                format.get_nchannels()
            );
            fallback_format()
        }
        Err(error) => {
            println!(
                "subtitles      loopback mix format unavailable ({error}); using default render device"
            );
            fallback_format()
        }
    };
    let native_rate = mix.get_samplespersec();
    println!(
        "subtitles      capture mix: {} Hz, {} ch, {} bits",
        native_rate,
        mix.get_nchannels(),
        mix.get_bitspersample()
    );
    // Preserve two separate game-mix channels so NPC speech can be probed
    // independently, as in Veyra. Only sample format conversion is left to
    // WASAPI; the rate conversion belongs to our resampler.
    let format = WaveFormat::new(32, 32, SampleType::Float, native_rate as usize, 2, None);
    client
        .initialize_client(
            &format,
            Direction::Capture,
            StreamMode::EventsShared {
                autoconvert: true,
                buffer_duration_hns: 0,
            },
            None,
        )
        .context("initializing audio loopback")?;
    let event = client
        .set_get_eventhandle()
        .context("creating game-audio event")?;
    let capture = client
        .get_audiocaptureclient()
        .context("opening audio capture buffer")?;
    client
        .start_stream()
        .context("starting audio loopback")?;
    let mut resampler = (native_rate != RATE).then(|| {
        println!(
            "subtitles      resampling {native_rate} Hz -> {RATE} Hz with a Kaiser polyphase filter"
        );
        PolyphaseResampler::new(native_rate, RATE, 2)
    });
    println!(
        "subtitles      audio loopback started ({}): {RATE} Hz, 2 ch",
        source.label()
    );

    let mut bytes = VecDeque::<u8>::new();
    let mut dump = match std::env::var("LARP_SUBTITLE_DUMP") {
        Ok(path) if !path.trim().is_empty() => match WavDump::open(Path::new(path.trim())) {
            Ok(dump) => {
                println!(
                    "subtitles      dumping captured audio to {} ({} s cap)",
                    path.trim(),
                    dump.limit / (u64::from(RATE) * 2)
                );
                Some(dump)
            }
            Err(error) => {
                println!("subtitles      audio dump disabled ({error})");
                None
            }
        },
        _ => None,
    };
    // The resampler can turn one native packet frame into zero or several
    // target frames, so every produced sample goes through one place.
    let mut produced = Vec::<f32>::with_capacity(4096);
    let mut pending = Vec::<f32>::with_capacity(8192);

    while !stop.load(Ordering::Acquire) {
        let packet_frames = capture
            .get_next_packet_size()
            .context("querying game-audio packet size")?
            .unwrap_or(0);
        if packet_frames > 0 {
            capture
                .read_from_device_to_deque(&mut bytes)
                .context("reading game-process audio")?;
            produced.clear();
            while bytes.len() >= 8 {
                let mut frame = [0.0f32; 2];
                for slot in &mut frame {
                    let sample = f32::from_le_bytes([
                        bytes.pop_front().unwrap(),
                        bytes.pop_front().unwrap(),
                        bytes.pop_front().unwrap(),
                        bytes.pop_front().unwrap(),
                    ]);
                    *slot = if sample.is_finite() { sample } else { 0.0 };
                }
                match resampler.as_mut() {
                    Some(resampler) => produced.extend(resampler.push(&frame)),
                    None => produced.extend_from_slice(&frame),
                }
            }
            if produced.is_empty() {
                let _ = event.wait_for_event(100);
                continue;
            }
            if let Some(dump) = dump.as_mut() {
                for &sample in &produced {
                    dump.write(sample);
                }
            }
            // Hand the audio over immediately: anything that blocks here stops
            // draining the loopback buffer and the engine drops packets.
            pending.extend_from_slice(&produced);
            let (lock, wake) = &*queue;
            let mut state = lock.lock().unwrap_or_else(|error| error.into_inner());
            state.packets += 1;
            for &sample in &pending {
                state.level_sum += f64::from(sample) * f64::from(sample);
                state.level_peak = state.level_peak.max(sample.abs());
            }
            state.level_count += pending.len() as u64 / 2;
            state.samples.extend(pending.drain(..));
            if state.samples.len() > QUEUE_LIMIT_FRAMES * 2 {
                let excess = state.samples.len() - QUEUE_LIMIT_FRAMES * 2;
                state.samples.drain(..excess);
                state.dropped_frames += (excess / 2) as u64;
            }
            drop(state);
            wake.notify_one();
        }
        // A timeout is expected when the title is quiet or no packet is ready.
        let _ = event.wait_for_event(100);
    }
    let _ = client.stop_stream();
    {
        let (lock, wake) = &*queue;
        let mut state = lock.lock().unwrap_or_else(|error| error.into_inner());
        state.finished = true;
        drop(state);
        wake.notify_one();
    }
    if let Some(dump) = dump {
        let seconds = dump.written as f64 / f64::from(RATE) / 2.0;
        dump.finish();
        println!("subtitles      audio dump closed ({seconds:.1} s)");
    }
    Ok(())
}

/// Consumes captured audio on its own thread so matching latency can never
/// stall the WASAPI reader.
fn match_loop(
    mut engine: larp_subtitles::SubtitleEngine,
    window_seconds: f32,
    warmup_seconds: f32,
    step_seconds: f32,
    queue: Arc<(Mutex<AudioQueue>, Condvar)>,
    stop: Arc<AtomicBool>,
) -> Result<()> {
    let window = (RATE as f32 * window_seconds).round() as usize;
    let step = (RATE as f32 * step_seconds).round().max(1.0) as usize;
    let warmup = (RATE as f32 * warmup_seconds).round() as usize;
    println!(
        "subtitles      matcher started: window {window_seconds}s, warmup {warmup_seconds}s, step {step_seconds}s"
    );

    let mut samples = VecDeque::<f32>::with_capacity(window * 2 + step * 2);
    let mut frame_count = 0u64;
    let mut since_step = 0usize;
    let mut current_text = None::<String>;
    // What produced the bands, so an F10 look change can re-lay what is up
    // instead of waiting for the next cue.
    let mut current_view = CaptionView::default();
    let mut current_events = Vec::<larp_subtitles::SubtitleEvent>::new();
    let mut current_look = larp_gpu::overlay::game_subtitle_look();
    let mut matches = 0u64;
    let report_every = Duration::from_secs(15);
    let mut last_report = Instant::now();
    let started = Instant::now();
    let mut delivered_frames = 0u64;
    let mut reported_drops = 0u64;
    let mut scratch = Vec::<f32>::new();

    while !stop.load(Ordering::Acquire) {
        let (lock, wake) = &*queue;
        let mut state = lock.lock().unwrap_or_else(|error| error.into_inner());
        if state.samples.is_empty() && !state.finished {
            let (next, _) = wake
                .wait_timeout(state, Duration::from_millis(100))
                .unwrap_or_else(|error| error.into_inner());
            state = next;
        }
        let finished = state.finished;
        scratch.clear();
        scratch.extend(state.samples.drain(..));
        let dropped = state.dropped_frames;
        let packets = state.packets;
        let level_sum = std::mem::take(&mut state.level_sum);
        let level_peak = std::mem::replace(&mut state.level_peak, 0.0);
        let level_count = std::mem::take(&mut state.level_count);
        drop(state);

        if dropped > reported_drops {
            let lost = (dropped - reported_drops) as f64 / f64::from(RATE);
            println!("subtitles      matcher fell behind; dropped {lost:.2} s of captured audio");
            tracing::warn!(lost, "LocalizationPlus matcher dropped captured audio");
            reported_drops = dropped;
        }

        for chunk in scratch.chunks_exact(2) {
            samples.push_back(chunk[0]);
            samples.push_back(chunk[1]);
            if samples.len() > window * 2 {
                samples.pop_front();
                samples.pop_front();
            }
            frame_count += 1;
            delivered_frames += 1;
            since_step += 1;
            if since_step >= step && samples.len() >= warmup * 2 {
                since_step %= step;
                let pcm = samples.iter().copied().collect::<Vec<_>>();
                let events =
                    engine.step_interleaved(&pcm, 2, frame_count as f64 / f64::from(RATE));
                let (next, identified) = select_caption(events.clone());
                if next != current_text {
                    match (&next, &identified) {
                        (Some(text), Some(id)) => {
                            matches += 1;
                            println!(
                                "subtitles      match #{matches} [{id}]: {}",
                                text.lines().collect::<Vec<_>>().join(" / ")
                            )
                        }
                        (None, Some(id)) => println!("subtitles      cleared [{id}]"),
                        _ => {}
                    }
                    current_text = next;
                }
                let view = caption_view(&events);
                if view != current_view {
                    push_view(&view, &current_view);
                    current_view = view;
                    current_events = events;
                    current_look = larp_gpu::overlay::game_subtitle_look();
                }
            }
        }

        // An F10 change to the language, labels, bands or plate repaints
        // what is up: re-lay it from the cue that produced it.
        let look = larp_gpu::overlay::game_subtitle_look();
        if look != current_look {
            current_look = look;
            if !current_events.is_empty() {
                let view = caption_view(&current_events);
                if view != current_view {
                    push_view(&view, &current_view);
                    current_view = view;
                }
            }
        }

        if last_report.elapsed() >= report_every {
            let rms_db = if level_count == 0 {
                f64::NEG_INFINITY
            } else {
                10.0 * (level_sum / level_count as f64).max(1e-12).log10()
            };
            let peak_db = 20.0 * f64::from(level_peak).max(1e-12).log10();
            if packets == 0 {
                println!(
                    "subtitles      no audio packets yet; check the title's sound output and capture source"
                );
            } else {
                println!(
                    "subtitles      listening: {matches} captions, {:.1} s captured in {:.1} s ({:.0}% of real time), audio rms {rms_db:.1} dB / peak {peak_db:.1} dB",
                    delivered_frames as f64 / f64::from(RATE),
                    started.elapsed().as_secs_f64(),
                    100.0 * delivered_frames as f64 / f64::from(RATE) / started.elapsed().as_secs_f64().max(0.001)
                );
                let d = larp_subtitles::diag::snapshot();
                println!(
                    "subtitles      match probe: {} probes, {} empty queries, {} posting hits, {} no-score, best votes {} (max query hashes {})",
                    d.probes,
                    d.empty_queries,
                    d.posting_hits,
                    d.no_scores,
                    d.best_votes,
                    d.max_query_hashes
                );
                println!(
                    "subtitles      match gates: top track {} offset {} votes {} second {} endpoints {}; rejected votes {} margin {} endpoints {} span {} position {}",
                    d.best_track,
                    d.best_offset,
                    d.best_votes,
                    d.best_second,
                    d.best_endpoints,
                    d.reject_votes,
                    d.reject_margin,
                    d.reject_endpoints,
                    d.reject_span,
                    d.reject_position
                );
            }
            last_report = Instant::now();
        }

        if finished && scratch.is_empty() {
            break;
        }
    }
    Ok(())
}

fn select_caption(
    events: Vec<larp_subtitles::SubtitleEvent>,
) -> (Option<String>, Option<String>) {
    let Some(event) = events.into_iter().max_by(|left, right| {
        left.priority
            .cmp(&right.priority)
            .then_with(|| left.channel.cmp(&right.channel))
    }) else {
        return (None, None);
    };
    let identified = format!(
        "{}:{}{}",
        event.channel,
        event.audio_id,
        if event.title.is_empty() {
            String::new()
        } else {
            format!(" {}", event.title)
        }
    );
    if let Some(reset) = event.police_reset.as_deref() {
        let label = match reset {
            "wasted" => "角色死亡",
            "busted" => "角色被捕",
            _ => "警情重置",
        };
        return (Some(format!("警情已重置 · {label}")), Some(identified));
    }
    let mut lines = Vec::with_capacity(3);
    if let Some(police) = event.police.as_ref() {
        if !police.summary.trim().is_empty() {
            lines.push(police.summary.trim().to_owned());
        }
        for (target, value) in &police.state {
            let label = match target.as_str() {
                "deployment" => "警力部署",
                "location" => "地点",
                "appearance" => "嫌疑人特征",
                "clothing" => "衣着",
                "vehicle" => "车辆",
                "evidence" => "证据",
                _ => continue,
            };
            let values = police_state_values(target, value);
            if !values.is_empty() {
                lines.push(format!("{label}：{}", values.join(" · ")));
            }
        }
        if let Some(order) = police.planned.get("deployment") {
            let values = police_state_values("deployment", order);
            if !values.is_empty() {
                lines.push(format!("后续指令：{}", values.join(" · ")));
            }
        }
        if !police.speaker_role.is_empty() && police.metadata_status == "verified_event" {
            let role = match police.speaker_role.as_str() {
                "dispatcher" => "调度员",
                "officer" => "警员",
                "suspect" => "嫌疑人",
                _ => police.speaker_role.as_str(),
            };
            lines.push(format!("说话人：{role}"));
        }
    }
    if let Some(music) = event.music {
        let title = if music.artist.is_empty() {
            music.title
        } else {
            format!("{} — {}", music.title, music.artist)
        };
        lines.push(title);
        if music.instrumental && music.current_index.is_none() {
            lines.push("纯音乐".to_owned());
        }
        for cue in music.cues {
            let active = music.current_index == Some(cue.index);
            let body = match cue_lines(cue.translation.trim(), cue.source.trim()) {
                Some(body) => body,
                None => continue,
            };
            lines.push(if active { body } else { format!("· {body}") });
        }
        return ((!lines.is_empty()).then(|| lines.join("\n")), Some(identified));
    }
    if !event.speaker.trim().is_empty() {
        lines.push(format!("{}:", event.speaker.trim()));
    }
    if let Some(body) = cue_lines(event.translation.trim(), event.source.trim()) {
        lines.push(body);
    }
    ((!lines.is_empty()).then(|| lines.join("\n")), Some(identified))
}

/// The lines a cue shows for its translation and its original, as the F10
/// subtitle look asks: one language by default, the original above it when
/// bilingual, and only the original when the pack is set to `original`.
fn cue_lines(translation: &str, source: &str) -> Option<String> {
    let look = larp_gpu::overlay::game_subtitle_look();
    let has_translation = !translation.is_empty();
    let has_source = !source.is_empty() && source != translation;
    let translated = || lyric_text(translation);
    let original = || lyric_text(source);
    match look.single {
        larp_gpu::overlay::SubtitleText::Original => has_source
            .then(original)
            .or_else(|| has_translation.then(translated)),
        larp_gpu::overlay::SubtitleText::Translation => {
            if !has_translation {
                return has_source.then(original);
            }
            if look.bilingual && has_source {
                return Some(format!("{}\n{}", translated(), original()));
            }
            Some(translated())
        }
    }
}

/// The bands for one recognition step. Lyrics go to a side list in the
/// scrolling style, otherwise into one of the horizontal bands.
#[derive(Clone, Debug, Default, PartialEq)]
struct CaptionView {
    bottom: Vec<SubtitleBlock>,
    top: Vec<SubtitleBlock>,
    lyrics: Vec<SubtitleBlock>,
    lyric_zone: SubtitleZone,
}

struct Speaker {
    label: String,
    color: [u8; 3],
}

fn hash_text(text: &str) -> u64 {
    let mut hash = 0xcbf2_9ce4_8422_2325u64;
    for byte in text.as_bytes() {
        hash ^= u64::from(*byte);
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    hash
}

/// Stable random passer-by name and one of Veyra's label colours. The same
/// recording always gets the same name and colour.
fn speaker_of(event: &larp_subtitles::SubtitleEvent) -> Option<Speaker> {
    let look = game_subtitle_look();
    let enabled = |bit: u16| look.speakers & bit != 0;
    let role = event
        .police
        .as_ref()
        .map(|police| police.speaker_role.as_str())
        .unwrap_or("");
    let role = if role.is_empty() {
        event.speaker.as_str()
    } else {
        role
    };
    match event.channel.as_str() {
        "music" => enabled(SPEAKER_MUSIC).then(|| Speaker {
            label: "音乐".to_owned(),
            color: speaker_color::MUSIC,
        }),
        "police_unified" => {
            let lower = role.to_ascii_lowercase();
            if lower.contains("air") {
                enabled(SPEAKER_AIR).then(|| Speaker {
                    label: if lower.contains("unit") {
                        "空中单位"
                    } else {
                        "空中支援"
                    }
                    .to_owned(),
                    color: if lower.contains("unit") {
                        speaker_color::AIR_UNIT
                    } else {
                        speaker_color::AIR
                    },
                })
            } else if lower.contains("swat") || lower.contains("tactical") {
                enabled(SPEAKER_SWAT).then(|| Speaker {
                    label: "特警".to_owned(),
                    color: speaker_color::SWAT,
                })
            } else {
                let dispatcher = lower.contains("dispatch");
                enabled(SPEAKER_POLICE).then(|| Speaker {
                    label: if lower.contains("suspect") {
                        "嫌疑人"
                    } else if dispatcher {
                        "调度员"
                    } else if lower.contains("officer") {
                        "警员"
                    } else {
                        "警察"
                    }
                    .to_owned(),
                    color: if dispatcher {
                        speaker_color::DISPATCHER
                    } else {
                        speaker_color::OFFICER
                    },
                })
            }
        }
        "radio" | "podcast" => enabled(SPEAKER_RADIO).then(|| Speaker {
            label: if event.channel == "podcast" {
                "播客"
            } else {
                "电台"
            }
            .to_owned(),
            color: speaker_color::RADIO,
        }),
        "npc" => enabled(SPEAKER_PASSERBY).then(|| {
            let seed = hash_text(&event.audio_id);
            let letter = (b'A' + (seed % 26) as u8) as char;
            Speaker {
                label: format!("路人{letter}"),
                color: speaker_color::PASSERBY_PALETTE[(seed / 26) as usize
                    % speaker_color::PASSERBY_PALETTE.len()],
            }
        }),
        _ => None,
    }
}

fn labelled(event: &larp_subtitles::SubtitleEvent, body: String) -> SubtitleBlock {
    let mut spans = Vec::new();
    if let Some(speaker) = speaker_of(event) {
        spans.push(SubtitleSpan {
            text: format!("{}：", speaker.label),
            color: speaker.color,
        });
    }
    spans.push(SubtitleSpan::plain(body));
    SubtitleBlock {
        spans,
        ..SubtitleBlock::default()
    }
}

fn police_blocks(event: &larp_subtitles::SubtitleEvent) -> Vec<SubtitleBlock> {
    let mut blocks = Vec::new();
    if let Some(reset) = event.police_reset.as_deref() {
        let label = match reset {
            "wasted" => "角色死亡",
            "busted" => "角色被捕",
            _ => "警情重置",
        };
        return vec![labelled(event, format!("警情已重置 · {label}"))];
    }
    let Some(police) = event.police.as_ref() else {
        return blocks;
    };
    if !police.summary.trim().is_empty() {
        blocks.push(labelled(event, police.summary.trim().to_owned()));
    }
    for (target, value) in &police.state {
        let label = match target.as_str() {
            "deployment" => "警力部署",
            "location" => "地点",
            "appearance" => "嫌疑人特征",
            "clothing" => "衣着",
            "vehicle" => "车辆",
            "evidence" => "证据",
            _ => continue,
        };
        let values = police_state_values(target, value);
        if !values.is_empty() {
            blocks.push(SubtitleBlock::plain(format!("{label}：{}", values.join(" · "))));
        }
    }
    if let Some(order) = police.planned.get("deployment") {
        let values = police_state_values("deployment", order);
        if !values.is_empty() {
            blocks.push(SubtitleBlock::plain(format!("后续指令：{}", values.join(" · "))));
        }
    }
    blocks
}

fn lyric_text_block(text: String) -> SubtitleBlock {
    let mut spans = Vec::new();
    if let Some(speaker) = speaker_of_music() {
        spans.push(SubtitleSpan {
            text: format!("{}：", speaker.label),
            color: speaker.color,
        });
    }
    spans.push(SubtitleSpan::plain(text));
    SubtitleBlock {
        spans,
        ..SubtitleBlock::default()
    }
}

fn speaker_of_music() -> Option<Speaker> {
    if game_subtitle_look().speakers & SPEAKER_MUSIC == 0 {
        return None;
    }
    Some(Speaker {
        label: "音乐".to_owned(),
        color: speaker_color::MUSIC,
    })
}

/// Lyric lines for the selected style. The scrolling form keeps neighbours
/// around the current cue; the duo and single forms use only one or two.
fn lyric_blocks(event: &larp_subtitles::SubtitleEvent) -> Vec<SubtitleBlock> {
    let Some(music) = event.music.as_ref() else {
        return Vec::new();
    };
    let look = game_subtitle_look();
    let current = music.current_index.unwrap_or(0);
    let make = |index: usize, active: bool| -> Option<SubtitleBlock> {
        let cue = music.cues.iter().find(|cue| cue.index == index)?;
        let body = cue_lines(cue.translation.trim(), cue.source.trim())?;
        let mut block = lyric_text_block(body);
        if active {
            block.scale = if look.lyrics_style == LyricsStyle::Scroll {
                1.22
            } else {
                1.1
            };
            if look.karaoke && cue.end > cue.start {
                block.progress = (((event.position - cue.start) / (cue.end - cue.start)).clamp(0.0, 1.0)) as f32;
            }
        }
        Some(block)
    };
    let align = |mut block: SubtitleBlock| -> SubtitleBlock {
        block.align = Some(match look.lyrics_style {
            LyricsStyle::DuoSplit if block.scale > 1.0 => TextAlign::Left,
            LyricsStyle::DuoSplit => TextAlign::Right,
            _ => look.lyrics_align,
        });
        block
    };
    match look.lyrics_style {
        LyricsStyle::Scroll => (current.saturating_sub(2)..=current.saturating_add(3))
            .filter_map(|index| make(index, index == current))
            .collect(),
        LyricsStyle::DuoSplit | LyricsStyle::DuoCenter => {
            let mut out = Vec::new();
            if let Some(block) = make(current, true) {
                out.push(align(block));
            }
            if let Some(next) = music.cues.iter().find(|cue| cue.index > current) {
                if let Some(body) = cue_lines(next.translation.trim(), next.source.trim()) {
                    out.push(align(lyric_text_block(body)));
                }
            }
            out
        }
        LyricsStyle::Single => make(current, true).into_iter().map(align).collect(),
    }
}

fn by_priority(left: &larp_subtitles::SubtitleEvent, right: &larp_subtitles::SubtitleEvent) -> std::cmp::Ordering {
    left.priority
        .cmp(&right.priority)
        .then_with(|| left.channel.cmp(&right.channel))
}

fn push_view(next: &CaptionView, previous: &CaptionView) {
    if next.bottom != previous.bottom {
        larp_gpu::overlay::set_game_subtitle_zone(SubtitleZone::Bottom, next.bottom.clone());
    }
    if next.top != previous.top {
        larp_gpu::overlay::set_game_subtitle_zone(SubtitleZone::Top, next.top.clone());
    }
    if next.lyrics != previous.lyrics || next.lyric_zone != previous.lyric_zone {
        larp_gpu::overlay::clear_game_subtitle_zone(SubtitleZone::LyricsLeft);
        larp_gpu::overlay::clear_game_subtitle_zone(SubtitleZone::LyricsRight);
        if !next.lyrics.is_empty()
            && matches!(
                next.lyric_zone,
                SubtitleZone::LyricsLeft | SubtitleZone::LyricsRight
            )
        {
            larp_gpu::overlay::set_game_subtitle_zone(next.lyric_zone, next.lyrics.clone());
        }
    }
}

fn caption_view(events: &[larp_subtitles::SubtitleEvent]) -> CaptionView {
    let look = game_subtitle_look();
    let mut view = CaptionView::default();
    view.lyric_zone = if look.lyrics_style == LyricsStyle::Scroll {
        match look.lyrics_side {
            Some(zone) => zone,
            None => SubtitleZone::Bottom,
        }
    } else {
        look.lyrics_fixed
    };
    let music = events.iter().filter(|event| event.music.is_some()).max_by(|a, b| by_priority(a, b));
    if let Some(music) = music {
        view.lyrics = lyric_blocks(music);
    }
    let police = events
        .iter()
        .filter(|event| event.channel == "police_unified")
        .max_by(|a, b| by_priority(a, b));
    let dialogue = events
        .iter()
        .filter(|event| event.channel != "police_unified" && event.music.is_none())
        .max_by(|a, b| by_priority(a, b));

    let mut top = Vec::new();
    let mut bottom = Vec::new();
    if let Some(event) = police {
        top.extend(police_blocks(event));
    }
    if let Some(event) = dialogue {
        let body = cue_lines(event.translation.trim(), event.source.trim());
        if let Some(body) = body {
            let block = labelled(event, body);
            if look.top_zone && !look.top_police_only {
                top.push(block.clone());
            }
            bottom.push(block);
        }
    }
    // Lyrics in a horizontal band own that band; dialogue moves to the other.
    if !view.lyrics.is_empty() && look.lyrics_style != LyricsStyle::Scroll {
        match view.lyric_zone {
            SubtitleZone::Top => {
                top = view.lyrics.clone();
                view.lyrics.clear();
            }
            SubtitleZone::Bottom => {
                bottom = view.lyrics.clone();
                view.lyrics.clear();
            }
            _ => {}
        }
    }
    // Police lines stay in the upper band only when that band is enabled;
    // otherwise they join the ordinary lower band.
    let lyric_owns_bottom = view.lyric_zone == SubtitleZone::Bottom
        && look.lyrics_style != LyricsStyle::Scroll;
    if !look.top_zone && !lyric_owns_bottom {
        bottom.extend(std::mem::take(&mut top));
    }
    view.top = top;
    view.bottom = bottom;
    view
}

fn police_state_values(target: &str, value: &serde_json::Value) -> Vec<String> {
    let mut values = Vec::new();
    match target {
        "location" => push_first_string(value, &["place", "placeLabelEn"], &mut values),
        "deployment" => {
            push_first_string(value, &["unit"], &mut values);
            if let Some(stage) = value.get("stage").and_then(serde_json::Value::as_str) {
                values.push(match stage {
                    "ordered" => "已下达命令".to_owned(),
                    "responding" => "正在响应".to_owned(),
                    "on_scene" => "已到达现场".to_owned(),
                    "searching" => "正在搜索".to_owned(),
                    "pursuing" => "正在追捕".to_owned(),
                    other => other.to_owned(),
                });
            }
        }
        "appearance" | "clothing" | "vehicle" | "evidence" => {
            collect_meaningful_strings(value, &mut values);
        }
        _ => {}
    }
    values.sort();
    values.dedup();
    values
}

fn push_first_string(value: &serde_json::Value, keys: &[&str], output: &mut Vec<String>) {
    for key in keys {
        if let Some(text) = value.get(key).and_then(serde_json::Value::as_str) {
            if !text.trim().is_empty() {
                output.push(text.trim().to_owned());
                return;
            }
        }
    }
}

fn collect_meaningful_strings(value: &serde_json::Value, output: &mut Vec<String>) {
    match value {
        serde_json::Value::String(text) if !text.trim().is_empty() => {
            output.push(text.trim().to_owned())
        }
        serde_json::Value::Array(values) => values
            .iter()
            .for_each(|value| collect_meaningful_strings(value, output)),
        serde_json::Value::Object(values) => values
            .iter()
            .filter(|(key, _)| {
                !key.ends_with("Key")
                    && !matches!(
                        key.as_str(),
                        "subjectId" | "source" | "role" | "evidence_source"
                    )
            })
            .for_each(|(_, value)| collect_meaningful_strings(value, output)),
        _ => {}
    }
}

fn lyric_text(value: &str) -> String {
    value
        .lines()
        .map(|line| line.trim_end().trim_end_matches(['.', '。', '．']))
        .collect::<Vec<_>>()
        .join("\n")
}

#[cfg(test)]
mod resample_tests {
    use super::*;

    fn convert(from: u32, to: u32, input: &[f32]) -> Vec<f32> {
        let mut resampler = PolyphaseResampler::new(from, to, 1);
        let mut out = Vec::new();
        for sample in input {
            out.extend(resampler.push(&[*sample]));
        }
        out
    }

    #[test]
    fn polyphase_resampler_keeps_a_constant_at_unity() {
        let out = convert(48_000, RATE, &vec![1.0; 9_600]);
        assert!(out.len() > 2_000, "output length {}", out.len());
        let tail = &out[400..out.len() - 20];
        assert!((tail.iter().sum::<f32>() / tail.len() as f32 - 1.0).abs() < 0.01);
    }

    #[test]
    fn polyphase_resampler_keeps_a_sine_frequency() {
        let input: Vec<f32> = (0..9_600)
            .map(|i| (2.0 * std::f64::consts::PI * 1_000.0 * i as f64 / 48_000.0).sin() as f32)
            .collect();
        let out = convert(48_000, RATE, &input);
        let tail = &out[400..out.len() - 20];
        let peak = tail.iter().map(|x| x.abs()).fold(0.0f32, f32::max);
        assert!(peak > 0.95 && peak < 1.05, "peak {peak}");
        let rising = tail
            .windows(2)
            .filter(|w| w[0] < 0.0 && w[1] >= 0.0)
            .count();
        // Count cycles from the trimmed tail's own duration: the first 400
        // and last 20 samples are dropped for filter warm-up/tail padding.
        let expected = (tail.len() as f64 * 1_000.0 / f64::from(RATE)).round() as usize;
        assert!(
            expected.abs_diff(rising) <= 3,
            "rising zero crossings {rising}, expected about {expected}"
        );
    }

    /// The matcher compares query hashes against a library built at 11.025 kHz.
    /// Capture always arrives at 48 kHz and is resampled down, so a resample
    /// that shifted landmarks would make every real match look like noise.
    /// Build a signal natively at 11.025 kHz, upsample it to 48 kHz, push it
    /// back through the production resampler, and require the fingerprints to
    /// still agree.
    #[test]
    fn resampled_audio_keeps_its_landmark_fingerprints() {
        use larp_subtitles::fingerprints;
        // A dense multi-tone signal so many bins carry landmarks.
        let native: Vec<f32> = (0..RATE as usize * 3)
            .map(|i| {
                let t = i as f32 / RATE as f32;
                let tones = [220.0, 470.0, 910.0, 1580.0, 2900.0]
                    .iter()
                    .map(|f| (std::f32::consts::TAU * f * t).sin())
                    .sum::<f32>();
                (tones / 5.0) * (0.5 + 0.5 * (std::f32::consts::TAU * 3.0 * t).sin())
            })
            .collect();
        let original = fingerprints(&native, 70.0);
        assert!(!original.is_empty(), "native signal produced no landmarks");

        // Upsample 11025 -> 48000 the way a game sink would emit it.
        let up = convert(RATE, 48_000, &native);
        // Push that 48 kHz stream back through the production resampler.
        let back = convert(48_000, RATE, &up);
        let roundtrip = fingerprints(&back, 70.0);
        assert!(
            !roundtrip.is_empty(),
            "round-tripped signal produced no landmarks"
        );

        // Compare hash multisets, ignoring the leading/trailing filter edges.
        use std::collections::HashMap;
        let mut a = HashMap::<u32, i32>::new();
        for f in &original {
            *a.entry(f.hash).or_default() += 1;
        }
        let mut b = HashMap::<u32, i32>::new();
        for f in &roundtrip {
            *b.entry(f.hash).or_default() += 1;
        }
        let overlap = a
            .keys()
            .filter(|h| b.contains_key(*h))
            .count() as f64
            / a.len().max(1) as f64;
        assert!(
            overlap > 0.75,
            "only {:.1}% of native hashes survive the 48k round trip ({} of {})",
            overlap * 100.0,
            a.keys().filter(|h| b.contains_key(*h)).count(),
            a.len()
        );
    }
}
