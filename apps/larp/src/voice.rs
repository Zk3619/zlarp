use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use opus_pure::{Application, OpusDecoder, OpusEncoder};
use std::collections::{HashMap, VecDeque};
use std::sync::{Mutex, OnceLock};

const RATE: u32 = 48_000;
const FRAME: usize = 960;
const QUEUE_LIMIT: usize = RATE as usize * 2;

fn capture() -> &'static Mutex<VecDeque<i16>> {
    static SAMPLES: OnceLock<Mutex<VecDeque<i16>>> = OnceLock::new();
    SAMPLES.get_or_init(|| Mutex::new(VecDeque::with_capacity(QUEUE_LIMIT)))
}

fn playback() -> &'static Mutex<VecDeque<i16>> {
    static SAMPLES: OnceLock<Mutex<VecDeque<i16>>> = OnceLock::new();
    SAMPLES.get_or_init(|| Mutex::new(VecDeque::with_capacity(QUEUE_LIMIT)))
}

fn decoders() -> &'static Mutex<HashMap<u16, OpusDecoder>> {
    static DECODERS: OnceLock<Mutex<HashMap<u16, OpusDecoder>>> = OnceLock::new();
    DECODERS.get_or_init(|| Mutex::new(HashMap::new()))
}

struct Devices {
    input: cpal::Stream,
    _output: cpal::Stream,
}

thread_local! {
    // Windows audio streams are !Send; the in-game tick creates and controls
    // them on its owning game thread.
    static DEVICES: std::cell::RefCell<Option<Devices>> = const { std::cell::RefCell::new(None) };
    static START_RESULT: std::cell::RefCell<Option<Result<(), String>>> = const { std::cell::RefCell::new(None) };
}

fn encoder() -> &'static Mutex<OpusEncoder> {
    static ENCODER: OnceLock<Mutex<OpusEncoder>> = OnceLock::new();
    ENCODER.get_or_init(|| {
        Mutex::new(
            OpusEncoder::new(RATE as i32, 1, Application::Voip).expect("valid Opus voice encoder"),
        )
    })
}

fn lock<T>(value: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    value.lock().unwrap_or_else(|error| error.into_inner())
}

/// Start the default input/output device pair once. Device errors are kept so
/// holding the push-to-talk key cannot repeatedly restart a failing backend.
pub fn start() -> Result<(), String> {
    START_RESULT.with(|result| {
        if let Some(result) = result.borrow().as_ref() {
            return result.clone();
        }
        let started = start_devices();
        *result.borrow_mut() = Some(started.clone());
        started
    })
}

fn start_devices() -> Result<(), String> {
    let host = cpal::default_host();
    let input = host
        .default_input_device()
        .ok_or("no default microphone is available")?;
    let output = host
        .default_output_device()
        .ok_or("no default speaker is available")?;
    let input_config = input
        .default_input_config()
        .map_err(|e| format!("could not open microphone configuration: {e}"))?;
    let output_config = output
        .default_output_config()
        .map_err(|e| format!("could not open speaker configuration: {e}"))?;
    let input_rate = input_config.sample_rate().0;
    let input_channels = usize::from(input_config.channels());
    let input_stream_config = input_config.config();
    let input_error = |error| tracing::warn!(target: "sixm", "microphone stream: {error}");
    let input_stream = match input_config.sample_format() {
        cpal::SampleFormat::F32 => input.build_input_stream::<f32, _, _>(
            &input_stream_config,
            make_input(
                |v: f32| (v.clamp(-1.0, 1.0) * 32767.0) as i16,
                input_rate,
                input_channels,
            ),
            input_error,
            None,
        ),
        cpal::SampleFormat::I16 => input.build_input_stream::<i16, _, _>(
            &input_stream_config,
            make_input(|v| v, input_rate, input_channels),
            input_error,
            None,
        ),
        cpal::SampleFormat::U16 => input.build_input_stream::<u16, _, _>(
            &input_stream_config,
            make_input(
                |v| (i32::from(v) - 32768) as i16,
                input_rate,
                input_channels,
            ),
            input_error,
            None,
        ),
        format => return Err(format!("unsupported microphone format: {format:?}")),
    }
    .map_err(|e| format!("could not start microphone: {e}"))?;

    let output_rate = output_config.sample_rate().0;
    let output_channels = usize::from(output_config.channels());
    let output_stream_config = output_config.config();
    let output_error = |error| tracing::warn!(target: "sixm", "speaker stream: {error}");
    let output_stream = match output_config.sample_format() {
        cpal::SampleFormat::F32 => output.build_output_stream::<f32, _, _>(
            &output_stream_config,
            make_output(|v| f32::from(v) / 32768.0, output_rate, output_channels),
            output_error,
            None,
        ),
        cpal::SampleFormat::I16 => output.build_output_stream::<i16, _, _>(
            &output_stream_config,
            make_output(|v| v, output_rate, output_channels),
            output_error,
            None,
        ),
        cpal::SampleFormat::U16 => output.build_output_stream::<u16, _, _>(
            &output_stream_config,
            make_output(
                |v| (i32::from(v) + 32768).clamp(0, u16::MAX.into()) as u16,
                output_rate,
                output_channels,
            ),
            output_error,
            None,
        ),
        format => return Err(format!("unsupported speaker format: {format:?}")),
    }
    .map_err(|e| format!("could not start speakers: {e}"))?;
    input_stream
        .play()
        .map_err(|e| format!("could not start microphone: {e}"))?;
    output_stream
        .play()
        .map_err(|e| format!("could not start speakers: {e}"))?;
    input_stream
        .pause()
        .map_err(|e| format!("could not pause microphone: {e}"))?;
    DEVICES.with(|devices| {
        *devices.borrow_mut() = Some(Devices {
            input: input_stream,
            _output: output_stream,
        })
    });
    Ok(())
}

fn make_input<T: Copy + Send + 'static>(
    convert: fn(T) -> i16,
    input_rate: u32,
    channels: usize,
) -> impl FnMut(&[T], &cpal::InputCallbackInfo) + Send + 'static {
    let mut phase = 0_u64;
    move |samples, _| {
        if channels == 0 || input_rate == 0 {
            return;
        }
        let mut queue = lock(capture());
        for frame in samples.chunks_exact(channels) {
            let mono = frame
                .iter()
                .map(|sample| i32::from(convert(*sample)))
                .sum::<i32>()
                / channels as i32;
            phase += u64::from(RATE);
            while phase >= u64::from(input_rate) {
                queue.push_back(mono.clamp(i16::MIN as i32, i16::MAX as i32) as i16);
                phase -= u64::from(input_rate);
            }
        }
        while queue.len() > QUEUE_LIMIT {
            queue.pop_front();
        }
    }
}

fn make_output<T: Copy + Send + 'static>(
    convert: fn(i16) -> T,
    output_rate: u32,
    channels: usize,
) -> impl FnMut(&mut [T], &cpal::OutputCallbackInfo) + Send + 'static {
    let mut phase = 0_u64;
    let mut previous = 0_i16;
    move |samples, _| {
        if channels == 0 || output_rate == 0 {
            return;
        }
        let mut queue = lock(playback());
        for frame in samples.chunks_exact_mut(channels) {
            phase += u64::from(RATE);
            let mut current = previous;
            while phase >= u64::from(output_rate) {
                current = queue.pop_front().unwrap_or(0);
                phase -= u64::from(output_rate);
            }
            previous = current;
            for sample in frame {
                *sample = convert(current);
            }
        }
    }
}

/// Return one 20 ms mono Opus packet when the microphone queue has a full frame.
pub fn next_packet() -> Option<Vec<u8>> {
    let samples: Vec<i16> = {
        let mut queue = lock(capture());
        if queue.len() < FRAME {
            return None;
        }
        queue.drain(..FRAME).collect()
    };
    let samples: Vec<f32> = samples
        .into_iter()
        .map(|sample| f32::from(sample) / 32768.0)
        .collect();
    let mut packet = vec![0_u8; sixm_client::MAX_VOICE_PAYLOAD];
    let size = lock(encoder()).encode(&samples, FRAME, &mut packet).ok()?;
    packet.truncate(size);
    Some(packet)
}

pub fn clear_capture() {
    lock(capture()).clear();
}

/// The microphone is started only while push-to-talk is held.
pub fn set_capture(enabled: bool) {
    static ENABLED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
    use std::sync::atomic::Ordering;
    if ENABLED.swap(enabled, Ordering::AcqRel) != enabled {
        DEVICES.with(|devices| {
            if let Some(devices) = devices.borrow().as_ref() {
                let result = if enabled {
                    devices.input.play().map_err(|e| e.to_string())
                } else {
                    devices.input.pause().map_err(|e| e.to_string())
                };
                if let Err(error) = result {
                    tracing::warn!(target: "sixm", "microphone capture state: {error}");
                }
            }
        });
    }
    if !enabled {
        clear_capture();
    }
}

/// Decode a received packet and append it to the shared output mixer queue.
pub fn receive(speaker: u16, packet: &[u8]) {
    let mut decoders = lock(decoders());
    let decoder = decoders
        .entry(speaker)
        .or_insert_with(|| OpusDecoder::new(RATE as i32, 1).expect("valid Opus voice decoder"));
    let mut decoded = [0.0_f32; FRAME];
    let Ok(frames) = decoder.decode(packet, FRAME, &mut decoded) else {
        return;
    };
    let mut queue = lock(playback());
    for sample in decoded.into_iter().take(frames) {
        queue.push_back((sample.clamp(-1.0, 1.0) * 32767.0) as i16);
    }
    while queue.len() > QUEUE_LIMIT {
        queue.pop_front();
    }
}
