use std::fs;
use rfd::FileDialog;
use journal_core::data::{
    export_to_json, export_to_markdown, parse_json_export, parse_markdown_export,
};
use journal_core::entry::Entry;
use journal_core::i18n::{I18n, Language};

pub struct DataManager;

impl DataManager {
    pub fn export_entries(entries: &[Entry], lang: Language) -> Result<bool, String> {
        let dialog_title = format!("{} - {}", I18n::AppTitle.tr(lang), I18n::BtnExport.tr(lang));

        let Some(path) = FileDialog::new()
            .set_title(&dialog_title)
            .add_filter("JSON Backup", &["json"])
            .add_filter("Markdown Diary", &["md", "txt"])
            .set_file_name("journal_backup.json")
            .save_file()
        else {
            return Ok(false);
        };

        let ext = path
            .extension()
            .and_then(|e| e.to_str())
            .unwrap_or("")
            .to_lowercase();

        let data_to_write = if ext == "json" {
            export_to_json(entries)?
        } else {
            export_to_markdown(entries)
        };

        fs::write(&path, data_to_write).map_err(|e| format!("Failed to write export file: {e}"))?;
        Ok(true)
    }

    pub fn import_entries(lang: Language) -> Result<Option<Vec<Entry>>, String> {
        let dialog_title = format!("{} - {}", I18n::AppTitle.tr(lang), I18n::BtnImport.tr(lang));

        let Some(path) = FileDialog::new()
            .set_title(&dialog_title)
            .add_filter("Supported Formats", &["json", "md", "txt"])
            .pick_file()
        else {
            return Ok(None);
        };

        let ext = path
            .extension()
            .and_then(|e| e.to_str())
            .unwrap_or("")
            .to_lowercase();

        let file_content =
            fs::read_to_string(&path).map_err(|e| format!("Failed to read file: {e}"))?;

        if ext == "json" {
            parse_json_export(&file_content).map(Some)
        } else {
            parse_markdown_export(&file_content).map(Some)
        }
    }
}
