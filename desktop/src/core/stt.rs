use std::path::{Path, PathBuf};
use futures_util::StreamExt;
use tokio::io::AsyncWriteExt;
use whisper_rs::{FullParams, SamplingStrategy, WhisperContext, WhisperContextParameters};
use crate::core::storage::models_dir;

#[derive(Clone, Debug, PartialEq)]
pub struct WhisperModelInfo {
    pub filename: &'static str,
    pub label: &'static str,
    pub size_label: &'static str,
    pub url: &'static str,
}

pub const AVAILABLE_MODELS: &[WhisperModelInfo] = &[
    WhisperModelInfo {
        filename: "ggml-tiny.bin",
        label: "Whisper Tiny (швидка)",
        size_label: "~75 MB",
        url: "https://huggingface.co/ggerganov/whisper.cpp/resolve/main/ggml-tiny.bin",
    },
    WhisperModelInfo {
        filename: "ggml-base.bin",
        label: "Whisper Base (рекомендовано)",
        size_label: "~142 MB",
        url: "https://huggingface.co/ggerganov/whisper.cpp/resolve/main/ggml-base.bin",
    },
    WhisperModelInfo {
        filename: "ggml-small.bin",
        label: "Whisper Small (найкраща якість)",
        size_label: "~466 MB",
        url: "https://huggingface.co/ggerganov/whisper.cpp/resolve/main/ggml-small.bin",
    },
];

pub fn model_path(filename: &str) -> PathBuf {
    models_dir().join(filename)
}

pub fn is_model_downloaded(filename: &str) -> bool {
    let path = model_path(filename);
    path.exists() && path.metadata().map(|m| m.len() > 10_000_000).unwrap_or(false)
}

pub fn find_model_info(filename: &str) -> Option<&'static WhisperModelInfo> {
    AVAILABLE_MODELS.iter().find(|m| m.filename == filename)
}

/// Downloads a Whisper GGML model atomically with progress callback (downloaded_bytes, total_bytes).
pub async fn download_model<F>(filename: &str, mut on_progress: F) -> Result<PathBuf, String>
where
    F: FnMut(u64, u64),
{
    let info = find_model_info(filename)
        .ok_or_else(|| format!("Unknown Whisper model: {filename}"))?;
    let target = model_path(filename);
    let tmp_path = models_dir().join(format!("{filename}.part"));

    let client = reqwest::Client::builder()
        .user_agent(format!("Journal-Desktop/{}", env!("CARGO_PKG_VERSION")))
        .build()
        .map_err(|e| format!("HTTP client error: {e}"))?;

    let response = client
        .get(info.url)
        .send()
        .await
        .map_err(|e| format!("Download failed: {e}"))?;

    if !response.status().is_success() {
        return Err(format!("Server returned status {}", response.status()));
    }

    let total = response.content_length().unwrap_or(0);
    let mut downloaded: u64 = 0;

    let mut file = tokio::fs::File::create(&tmp_path)
        .await
        .map_err(|e| format!("Cannot create model file: {e}"))?;

    let mut stream = response.bytes_stream();
    while let Some(chunk) = stream.next().await {
        let bytes = chunk.map_err(|e| format!("Download stream interrupted: {e}"))?;
        file.write_all(&bytes)
            .await
            .map_err(|e| format!("Disk write error: {e}"))?;
        downloaded += bytes.len() as u64;
        on_progress(downloaded, total);
    }

    file.flush()
        .await
        .map_err(|e| format!("Flush error: {e}"))?;
    drop(file);

    tokio::fs::rename(&tmp_path, &target)
        .await
        .map_err(|e| format!("Failed to finalize model file: {e}"))?;

    Ok(target)
}

/// Offline speech-to-text transcription using whisper.cpp (must be run on a blocking thread).
pub fn transcribe_samples(
    model_file: &Path,
    samples_16k: &[f32],
    language: &str,
) -> Result<String, String> {
    if samples_16k.is_empty() {
        return Ok(String::new());
    }
    if !model_file.exists() {
        return Err("Whisper model file not found".to_string());
    }

    let path_str = model_file
        .to_str()
        .ok_or_else(|| "Invalid UTF-8 model path".to_string())?;

    let ctx = WhisperContext::new_with_params(path_str, WhisperContextParameters::default())
        .map_err(|e| format!("Failed to load Whisper model: {e}"))?;

    let mut state = ctx
        .create_state()
        .map_err(|e| format!("Failed to create Whisper state: {e}"))?;

    let mut params = FullParams::new(SamplingStrategy::Greedy { best_of: 1 });
    if language == "auto" || language.is_empty() {
        params.set_language(None);
    } else {
        params.set_language(Some(language));
    }
    params.set_translate(false);
    params.set_print_special(false);
    params.set_print_progress(false);
    params.set_print_realtime(false);
    params.set_print_timestamps(false);

    let threads = std::thread::available_parallelism()
        .map(|n| n.get().clamp(1, 6) as i32)
        .unwrap_or(2);
    params.set_n_threads(threads);

    state
        .full(params, samples_16k)
        .map_err(|e| format!("Whisper transcription failed: {e}"))?;

    let num_segments = state.full_n_segments();

    let mut out = String::new();
    for i in 0..num_segments {
        if let Some(seg) = state.get_segment(i) {
            if let Ok(text) = seg.to_str_lossy() {
                let cleaned = text.trim();
                if !cleaned.is_empty() {
                    if !out.is_empty() {
                        out.push(' ');
                    }
                    out.push_str(cleaned);
                }
            }
        }
    }

    Ok(out.trim().to_string())
}
