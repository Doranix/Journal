use std::fs;
use crate::ui::color::SystemMode;
use crate::core::i18n::*;
use serde::{Deserialize, Serialize};


#[derive(Clone, PartialEq, Serialize, Deserialize, Debug)]
pub struct ExConfig {
    pub theme: SystemMode,
    pub language: Language,
    pub autosave: bool,
    pub auto_save_sec: u64,
    pub config_path: String,
}


impl Default for ExConfig {
    fn default() -> Self{
        Self {
            theme: SystemMode::Night,
            language: Language::Pl,
            autosave: false,
            auto_save_sec: 0,
            config_path: {
                if let Some(path) = dirs::config_dir() {
                    let config_dir = path.join("Journal");

                    let _ = fs::create_dir_all(&config_dir);

                    config_dir.join("config.toml").to_string_lossy().into_owned()
                } else {
                    "config.toml".to_string()
                }
            },
        }
    }
}


impl ExConfig {
    pub fn load() -> Self {
        let default_config = ExConfig::default();

        match fs::read_to_string(&default_config.config_path) {
            Ok(contents) => {
                toml::from_str::<Self>(&contents).unwrap_or(default_config)
            },

            Err(_) => {
                default_config.save();
                default_config
            }
        }
    }

    pub fn save(&self) {
        let file_content = toml::to_string(&self).unwrap_or_default();

        fs::write(&self.config_path, file_content).expect("Failed to save config file");
    }
}