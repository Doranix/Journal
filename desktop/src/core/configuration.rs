use std::fs;
use std::path::PathBuf;
use serde::{Deserialize, Serialize};
use crate::core::i18n::Language;
use crate::ui::design::theme::SystemMode;

fn default_autosave() -> bool {
    true
}

fn default_autosave_sec() -> u64 {
    3
}

fn default_whisper_model() -> String {
    "ggml-base.bin".to_string()
}

fn default_stt_language() -> String {
    "auto".to_string()
}

#[derive(Clone, PartialEq, Serialize, Deserialize, Debug)]
pub struct ExConfig {
    pub theme: SystemMode,
    pub language: Language,
    #[serde(default = "default_autosave")]
    pub autosave: bool,
    #[serde(default = "default_autosave_sec")]
    pub auto_save_sec: u64,
    #[serde(default = "default_whisper_model")]
    pub whisper_model: String,
    #[serde(default = "default_stt_language")]
    pub stt_language: String,
    #[serde(default)]
    pub format_bar_always_visible: bool,
    #[serde(skip)]
    pub config_path: String,
}

impl Default for ExConfig {
    fn default() -> Self {
        Self {
            theme: SystemMode::Night,
            language: Language::Uk,
            autosave: default_autosave(),
            auto_save_sec: default_autosave_sec(),
            whisper_model: default_whisper_model(),
            stt_language: default_stt_language(),
            format_bar_always_visible: false,
            config_path: resolve_config_path().to_string_lossy().into_owned(),
        }
    }
}

pub fn resolve_config_path() -> PathBuf {
    if let Some(path) = dirs::config_dir() {
        let config_dir = path.join("Journal");
        let _ = fs::create_dir_all(&config_dir);
        config_dir.join("config.toml")
    } else {
        PathBuf::from("config.toml")
    }
}

impl ExConfig {
    pub fn load() -> Self {
        let path = resolve_config_path();
        let path_str = path.to_string_lossy().into_owned();
        let mut default_config = ExConfig::default();
        default_config.config_path = path_str.clone();

        match fs::read_to_string(&path) {
            Ok(contents) => {
                let mut loaded = toml::from_str::<Self>(&contents).unwrap_or(default_config);
                loaded.config_path = path_str;
                if loaded.auto_save_sec == 0 {
                    loaded.auto_save_sec = default_autosave_sec();
                }
                loaded
            }
            Err(_) => {
                let _ = default_config.save();
                default_config
            }
        }
    }

    pub fn save(&self) -> Result<(), String> {
        let path = resolve_config_path();
        let toml_string = toml::to_string_pretty(self)
            .map_err(|e| format!("Failed to serialize configuration: {e}"))?;
        fs::write(&path, toml_string).map_err(|e| format!("Failed to save configuration: {e}"))?;
        Ok(())
    }
}
