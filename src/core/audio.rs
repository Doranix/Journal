use std::fs::File;
use std::io::BufReader;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, mpsc};
use std::thread::{self, JoinHandle};
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use cpal::SampleFormat;
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use rodio::{Decoder, OutputStream, OutputStreamHandle, Sink};
use crate::core::storage::audio_dir;

pub const TARGET_SAMPLE_RATE: u32 = 16_000;
const LIVE_WAVEFORM_BARS: usize = 48;

pub struct RecordedAudio {
    pub filename: String,
    pub full_path: PathBuf,
    pub duration_secs: u32,
    pub samples_16k: Vec<f32>,
}

pub struct RecordingHandle {
    stop_flag: Arc<AtomicBool>,
    levels: Arc<Mutex<Vec<f32>>>,
    join_handle: Option<JoinHandle<Result<(Vec<f32>, u32), String>>>,
}

impl RecordingHandle {
    pub fn start() -> Result<Self, String> {
        let stop_flag = Arc::new(AtomicBool::new(false));
        let stop_clone = Arc::clone(&stop_flag);
        let levels = Arc::new(Mutex::new(vec![0.05; LIVE_WAVEFORM_BARS]));
        let levels_clone = Arc::clone(&levels);

        let host = cpal::default_host();
        let device = host
            .default_input_device()
            .ok_or_else(|| "Мікрофон не знайдено / No input microphone found".to_string())?;
        let config = device
            .default_input_config()
            .map_err(|e| format!("Не вдалося отримати конфіг мікрофона: {e}"))?;

        let sample_rate = config.sample_rate().0;
        let channels = config.channels() as usize;
        let sample_format = config.sample_format();
        let stream_config: cpal::StreamConfig = config.into();

        let join_handle = thread::spawn(move || -> Result<(Vec<f32>, u32), String> {
            let buffer: Arc<Mutex<Vec<f32>>> =
                Arc::new(Mutex::new(Vec::with_capacity(sample_rate as usize * 10)));
            let buf_clone = Arc::clone(&buffer);

            let err_fn = |err| {
                eprintln!("Audio stream error: {err}");
            };

            let stream = match sample_format {
                SampleFormat::F32 => device.build_input_stream(
                    &stream_config,
                    move |data: &[f32], _| push_mono_f32(&buf_clone, &levels_clone, data, channels),
                    err_fn,
                    None,
                ),
                SampleFormat::I16 => device.build_input_stream(
                    &stream_config,
                    move |data: &[i16], _| {
                        let converted: Vec<f32> = data.iter().map(|&s| s as f32 / 32768.0).collect();
                        push_mono_f32(&buf_clone, &levels_clone, &converted, channels);
                    },
                    err_fn,
                    None,
                ),
                SampleFormat::U16 => device.build_input_stream(
                    &stream_config,
                    move |data: &[u16], _| {
                        let converted: Vec<f32> = data
                            .iter()
                            .map(|&s| (s as f32 - 32768.0) / 32768.0)
                            .collect();
                        push_mono_f32(&buf_clone, &levels_clone, &converted, channels);
                    },
                    err_fn,
                    None,
                ),
                other => return Err(format!("Unsupported microphone sample format: {other:?}")),
            }
            .map_err(|e| format!("Failed to open microphone stream: {e}"))?;

            stream
                .play()
                .map_err(|e| format!("Failed to start microphone capture: {e}"))?;

            while !stop_clone.load(Ordering::Relaxed) {
                thread::sleep(Duration::from_millis(40));
            }

            drop(stream);

            let raw_samples = buffer.lock().map_err(|e| e.to_string())?.clone();
            Ok((raw_samples, sample_rate))
        });

        Ok(Self {
            stop_flag,
            levels,
            join_handle: Some(join_handle),
        })
    }

    pub fn levels(&self) -> Arc<Mutex<Vec<f32>>> {
        Arc::clone(&self.levels)
    }

    pub fn stop_and_save(mut self, save_wav: bool) -> Result<RecordedAudio, String> {
        self.stop_flag.store(true, Ordering::Relaxed);
        let handle = self
            .join_handle
            .take()
            .ok_or_else(|| "Recording already stopped".to_string())?;

        let (raw_samples, src_rate) = handle
            .join()
            .map_err(|_| "Audio recording thread panicked".to_string())??;

        let samples_16k = resample_linear(&raw_samples, src_rate, TARGET_SAMPLE_RATE);
        let duration_secs = ((samples_16k.len() as f64) / (TARGET_SAMPLE_RATE as f64)).round() as u32;

        let ts = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_millis();
        let filename = format!("voice_{ts}.wav");
        let full_path = audio_dir().join(&filename);

        if save_wav {
            write_wav_16k(&full_path, &samples_16k)?;
        }

        Ok(RecordedAudio {
            filename,
            full_path,
            duration_secs: duration_secs.max(1),
            samples_16k,
        })
    }
}

impl Drop for RecordingHandle {
    fn drop(&mut self) {
        self.stop_flag.store(true, Ordering::Relaxed);
    }
}

fn push_mono_f32(
    dest: &Arc<Mutex<Vec<f32>>>,
    levels: &Arc<Mutex<Vec<f32>>>,
    interleaved: &[f32],
    channels: usize,
) {
    let ch = channels.max(1);
    let mut sum_sq = 0.0_f32;
    let mut count = 0_usize;

    if let Ok(mut guard) = dest.lock() {
        for frame in interleaved.chunks(ch) {
            let sum: f32 = frame.iter().copied().sum();
            let mono = (sum / ch as f32).clamp(-1.0, 1.0);
            guard.push(mono);
            sum_sq += mono * mono;
            count += 1;
        }
    }

    if count > 0 {
        let rms = (sum_sq / count as f32).sqrt();
        // Perceptual boost so quiet speech reads well on waveform bars
        let normalized = (rms * 4.2).clamp(0.06, 1.0);
        if let Ok(mut lv) = levels.lock() {
            if lv.len() >= LIVE_WAVEFORM_BARS {
                lv.remove(0);
            }
            lv.push(normalized);
        }
    }
}

pub fn resample_linear(input: &[f32], from_rate: u32, to_rate: u32) -> Vec<f32> {
    if input.is_empty() || from_rate == 0 || to_rate == 0 {
        return Vec::new();
    }
    if from_rate == to_rate {
        return input.to_vec();
    }
    let ratio = from_rate as f64 / to_rate as f64;
    let out_len = ((input.len() as f64) / ratio).floor() as usize;
    let mut output = Vec::with_capacity(out_len);

    for i in 0..out_len {
        let src_pos = i as f64 * ratio;
        let idx = src_pos.floor() as usize;
        let frac = (src_pos - idx as f64) as f32;
        let s0 = input[idx];
        let s1 = input.get(idx + 1).copied().unwrap_or(s0);
        output.push(s0 + (s1 - s0) * frac);
    }
    output
}

pub fn write_wav_16k(path: &PathBuf, samples: &[f32]) -> Result<(), String> {
    let spec = hound::WavSpec {
        channels: 1,
        sample_rate: TARGET_SAMPLE_RATE,
        bits_per_sample: 16,
        sample_format: hound::SampleFormat::Int,
    };
    let mut writer =
        hound::WavWriter::create(path, spec).map_err(|e| format!("Failed to create WAV: {e}"))?;
    for &sample in samples {
        let s = (sample.clamp(-1.0, 1.0) * i16::MAX as f32) as i16;
        writer
            .write_sample(s)
            .map_err(|e| format!("Failed to write WAV sample: {e}"))?;
    }
    writer
        .finalize()
        .map_err(|e| format!("Failed to finalize WAV: {e}"))?;
    Ok(())
}

pub fn load_wav_as_16k_f32(filename: &str) -> Result<Vec<f32>, String> {
    let path = audio_dir().join(filename);
    let mut reader =
        hound::WavReader::open(&path).map_err(|e| format!("Failed to open WAV {filename}: {e}"))?;
    let spec = reader.spec();
    let channels = spec.channels.max(1) as usize;

    let raw: Vec<f32> = match spec.sample_format {
        hound::SampleFormat::Int => reader
            .samples::<i16>()
            .filter_map(Result::ok)
            .map(|s| s as f32 / 32768.0)
            .collect(),
        hound::SampleFormat::Float => reader
            .samples::<f32>()
            .filter_map(Result::ok)
            .collect(),
    };

    let mono: Vec<f32> = if channels == 1 {
        raw
    } else {
        raw.chunks(channels)
            .map(|c| c.iter().sum::<f32>() / channels as f32)
            .collect()
    };

    Ok(resample_linear(&mono, spec.sample_rate, TARGET_SAMPLE_RATE))
}

/// Computes normalized acoustic peak bars in 0.08..=1.0 for UI waveform visualization.
pub fn compute_waveform_peaks(filename: &str, bars: usize) -> Result<Vec<f32>, String> {
    let bars = bars.max(8);
    let samples = load_wav_as_16k_f32(filename)?;
    if samples.is_empty() {
        return Ok(vec![0.1; bars]);
    }

    let chunk_size = (samples.len() / bars).max(1);
    let mut raw_peaks: Vec<f32> = Vec::with_capacity(bars);
    let mut global_max = 0.01_f32;

    for i in 0..bars {
        let start = i * chunk_size;
        if start >= samples.len() {
            raw_peaks.push(0.0);
            continue;
        }
        let end = ((i + 1) * chunk_size).min(samples.len());
        let peak = samples[start..end]
            .iter()
            .fold(0.0_f32, |acc, &s| acc.max(s.abs()));
        global_max = global_max.max(peak);
        raw_peaks.push(peak);
    }

    Ok(raw_peaks
        .into_iter()
        .map(|p| (p / global_max).clamp(0.08, 1.0))
        .collect())
}

#[derive(Clone, Debug, Default)]
pub struct PlaybackState {
    pub active_voice_id: Option<u64>,
    pub is_playing: bool,
    pub position_secs: f32,
    pub duration_secs: f32,
    pub last_error: Option<String>,
}

enum PlayerCmd {
    Play {
        voice_id: u64,
        filename: String,
        duration_secs: u32,
    },
    TogglePause,
    Seek(f32),
    Stop,
}

#[derive(Clone)]
pub struct AudioPlayer {
    tx: mpsc::Sender<PlayerCmd>,
    state: Arc<Mutex<PlaybackState>>,
}

impl AudioPlayer {
    pub fn new() -> Self {
        let (tx, rx) = mpsc::channel::<PlayerCmd>();
        let state = Arc::new(Mutex::new(PlaybackState::default()));
        let state_bg = Arc::clone(&state);

        thread::spawn(move || {
            let mut stream_pair: Option<(OutputStream, OutputStreamHandle)> = None;
            let mut active_sink: Option<Sink> = None;

            loop {
                match rx.recv_timeout(Duration::from_millis(45)) {
                    Ok(cmd) => match cmd {
                        PlayerCmd::Play {
                            voice_id,
                            filename,
                            duration_secs,
                        } => {
                            if let Some(old) = active_sink.take() {
                                old.stop();
                            }

                            if stream_pair.is_none() {
                                match OutputStream::try_default() {
                                    Ok(pair) => stream_pair = Some(pair),
                                    Err(e) => {
                                        if let Ok(mut st) = state_bg.lock() {
                                            st.is_playing = false;
                                            st.active_voice_id = None;
                                            st.last_error = Some(format!("Audio output error: {e}"));
                                        }
                                        continue;
                                    }
                                }
                            }

                            let Some((_, ref handle)) = stream_pair else { continue };
                            let path = audio_dir().join(&filename);
                            let file = match File::open(&path) {
                                Ok(f) => f,
                                Err(e) => {
                                    if let Ok(mut st) = state_bg.lock() {
                                        st.is_playing = false;
                                        st.active_voice_id = None;
                                        st.last_error = Some(format!("Missing audio file: {e}"));
                                    }
                                    continue;
                                }
                            };

                            let source = match Decoder::new(BufReader::new(file)) {
                                Ok(s) => s,
                                Err(e) => {
                                    if let Ok(mut st) = state_bg.lock() {
                                        st.is_playing = false;
                                        st.active_voice_id = None;
                                        st.last_error = Some(format!("Audio decode error: {e}"));
                                    }
                                    continue;
                                }
                            };

                            match Sink::try_new(handle) {
                                Ok(sink) => {
                                    sink.append(source);
                                    sink.play();
                                    active_sink = Some(sink);
                                    if let Ok(mut st) = state_bg.lock() {
                                        st.active_voice_id = Some(voice_id);
                                        st.is_playing = true;
                                        st.position_secs = 0.0;
                                        st.duration_secs = (duration_secs.max(1)) as f32;
                                        st.last_error = None;
                                    }
                                }
                                Err(e) => {
                                    if let Ok(mut st) = state_bg.lock() {
                                        st.is_playing = false;
                                        st.active_voice_id = None;
                                        st.last_error = Some(format!("Sink error: {e}"));
                                    }
                                }
                            }
                        }
                        PlayerCmd::TogglePause => {
                            if let Some(ref sink) = active_sink {
                                if sink.is_paused() {
                                    sink.play();
                                    if let Ok(mut st) = state_bg.lock() {
                                        st.is_playing = true;
                                    }
                                } else {
                                    sink.pause();
                                    if let Ok(mut st) = state_bg.lock() {
                                        st.is_playing = false;
                                    }
                                }
                            }
                        }
                        PlayerCmd::Seek(ratio) => {
                            if let Some(ref sink) = active_sink {
                                let total = state_bg
                                    .lock()
                                    .map(|s| s.duration_secs)
                                    .unwrap_or(1.0);
                                let target = (ratio.clamp(0.0, 0.995) * total).max(0.0);
                                let _ = sink.try_seek(Duration::from_secs_f32(target));
                                if let Ok(mut st) = state_bg.lock() {
                                    st.position_secs = target;
                                }
                            }
                        }
                        PlayerCmd::Stop => {
                            if let Some(old) = active_sink.take() {
                                old.stop();
                            }
                            if let Ok(mut st) = state_bg.lock() {
                                st.active_voice_id = None;
                                st.is_playing = false;
                                st.position_secs = 0.0;
                            }
                        }
                    },
                    Err(mpsc::RecvTimeoutError::Timeout) => {
                        if let Some(ref sink) = active_sink {
                            if sink.empty() {
                                active_sink = None;
                                if let Ok(mut st) = state_bg.lock() {
                                    st.active_voice_id = None;
                                    st.is_playing = false;
                                    st.position_secs = 0.0;
                                }
                            } else if let Ok(mut st) = state_bg.lock() {
                                st.position_secs = sink.get_pos().as_secs_f32().min(st.duration_secs);
                            }
                        }
                    }
                    Err(mpsc::RecvTimeoutError::Disconnected) => break,
                }
            }
        });

        Self { tx, state }
    }

    pub fn play(&self, voice_id: u64, filename: String, duration_secs: u32) {
        let _ = self.tx.send(PlayerCmd::Play {
            voice_id,
            filename,
            duration_secs,
        });
    }

    pub fn toggle_pause(&self) {
        let _ = self.tx.send(PlayerCmd::TogglePause);
    }

    pub fn seek(&self, ratio: f32) {
        let _ = self.tx.send(PlayerCmd::Seek(ratio));
    }

    pub fn stop(&self) {
        let _ = self.tx.send(PlayerCmd::Stop);
    }

    pub fn snapshot(&self) -> PlaybackState {
        self.state.lock().map(|s| s.clone()).unwrap_or_default()
    }
}

impl Default for AudioPlayer {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_resample_linear_rate() {
        let input = vec![0.0_f32; 48_000];
        let out = resample_linear(&input, 48_000, 16_000);
        assert_eq!(out.len(), 16_000);
    }
}
