use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};
use std::time::Duration;
use cpal::SampleFormat;
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};

pub const TARGET_SAMPLE_RATE: u32 = 16_000;

pub struct RecordedDictation {
    pub duration_secs: u32,
    pub samples_16k: Vec<f32>,
}

/// Captures microphone audio into memory and resamples to 16 kHz mono f32 for offline Whisper STT.
pub struct RecordingHandle {
    stop_flag: Arc<AtomicBool>,
    join_handle: Option<JoinHandle<Result<(Vec<f32>, u32), String>>>,
}

impl RecordingHandle {
    pub fn start() -> Result<Self, String> {
        let stop_flag = Arc::new(AtomicBool::new(false));
        let stop_clone = Arc::clone(&stop_flag);

        let host = cpal::default_host();
        let device = host
            .default_input_device()
            .ok_or_else(|| "No input microphone found".to_string())?;
        let config = device
            .default_input_config()
            .map_err(|e| format!("Failed to get microphone configuration: {e}"))?;

        let sample_rate = config.sample_rate();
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
                    move |data: &[f32], _| push_mono_f32(&buf_clone, data, channels),
                    err_fn,
                    None,
                ),
                SampleFormat::I16 => device.build_input_stream(
                    &stream_config,
                    move |data: &[i16], _| {
                        let converted: Vec<f32> =
                            data.iter().map(|&s| s as f32 / 32768.0).collect();
                        push_mono_f32(&buf_clone, &converted, channels);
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
                        push_mono_f32(&buf_clone, &converted, channels);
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
            join_handle: Some(join_handle),
        })
    }

    pub fn stop(mut self) -> Result<RecordedDictation, String> {
        self.stop_flag.store(true, Ordering::Relaxed);
        let handle = self
            .join_handle
            .take()
            .ok_or_else(|| "Recording already stopped".to_string())?;

        let (raw_samples, src_rate) = handle
            .join()
            .map_err(|_| "Audio recording thread panicked".to_string())??;

        let samples_16k = resample_linear(&raw_samples, src_rate, TARGET_SAMPLE_RATE);
        let duration_secs =
            ((samples_16k.len() as f64) / (TARGET_SAMPLE_RATE as f64)).round() as u32;

        Ok(RecordedDictation {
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

fn push_mono_f32(dest: &Arc<Mutex<Vec<f32>>>, interleaved: &[f32], channels: usize) {
    let ch = channels.max(1);
    if let Ok(mut guard) = dest.lock() {
        for frame in interleaved.chunks(ch) {
            let sum: f32 = frame.iter().copied().sum();
            let mono = (sum / ch as f32).clamp(-1.0, 1.0);
            guard.push(mono);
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_resample_linear_rate() {
        let input = vec![0.0_f32; 48_000];
        let out = resample_linear(&input, 48_000, TARGET_SAMPLE_RATE);
        assert_eq!(out.len(), 16_000);
    }
}
