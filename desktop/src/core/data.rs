use std::fs;
use rfd::FileDialog;
use journal_core::data::{export_to_json, export_to_markdown};
use journal_core::entry::Entry;
use journal_core::i18n::{I18n, Language};
use journal_core::importers::{
    export_markdown_folder, import_auto_from_path, import_markdown_folder,
};
use journal_core::pdf::export_entries_to_pdf;
use crate::ui::design::fonts::{
    LORA_BOLD_BYTES, LORA_BOLD_ITALIC_BYTES, LORA_ITALIC_BYTES, LORA_REGULAR_BYTES,
};

pub struct DataManager;

impl DataManager {
    pub fn export_entries(entries: &[Entry], lang: Language) -> Result<bool, String> {
        let dialog_title = format!("{} - {}", I18n::AppTitle.tr(lang), I18n::BtnExport.tr(lang));

        let Some(path) = FileDialog::new()
            .set_title(&dialog_title)
            .add_filter("JSON Backup (v2)", &["json"])
            .add_filter("Markdown Diary", &["md", "txt"])
            .add_filter("Archival PDF (Lora)", &["pdf"])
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

        if ext == "pdf" {
            let pdf_bytes = export_entries_to_pdf(
                entries,
                I18n::AppTitle.tr(lang),
                lang,
                LORA_REGULAR_BYTES,
                LORA_BOLD_BYTES,
                LORA_ITALIC_BYTES,
                LORA_BOLD_ITALIC_BYTES,
            )?;
            fs::write(&path, pdf_bytes).map_err(|e| format!("Failed to write PDF file: {e}"))?;
        } else {
            let data_to_write = if ext == "json" {
                export_to_json(entries)?
            } else {
                export_to_markdown(entries)
            };
            fs::write(&path, data_to_write)
                .map_err(|e| format!("Failed to write export file: {e}"))?;
        }
        Ok(true)
    }

    pub fn export_folder(entries: &[Entry], lang: Language) -> Result<bool, String> {
        let dialog_title = format!(
            "{} - {}",
            I18n::AppTitle.tr(lang),
            I18n::BtnExportFolder.tr(lang)
        );
        let Some(dir) = FileDialog::new().set_title(&dialog_title).pick_folder() else {
            return Ok(false);
        };
        export_markdown_folder(entries, &dir)?;
        Ok(true)
    }

    /// Supports Journal v2 JSON/MD, Day One JSON/ZIP, Diarium JSON, Journey JSON/ZIP, and single `.md` files.
    pub fn import_entries(lang: Language) -> Result<Option<Vec<Entry>>, String> {
        let dialog_title = format!("{} - {}", I18n::AppTitle.tr(lang), I18n::BtnImport.tr(lang));

        let Some(path) = FileDialog::new()
            .set_title(&dialog_title)
            .add_filter(
                "Journal / Day One / Diarium / Journey",
                &["json", "zip", "md", "txt"],
            )
            .pick_file()
        else {
            return Ok(None);
        };

        import_auto_from_path(&path).map(Some)
    }

    pub fn import_folder(lang: Language) -> Result<Option<Vec<Entry>>, String> {
        let dialog_title = format!(
            "{} - {}",
            I18n::AppTitle.tr(lang),
            I18n::BtnImportFolder.tr(lang)
        );
        let Some(dir) = FileDialog::new().set_title(&dialog_title).pick_folder() else {
            return Ok(None);
        };
        import_markdown_folder(&dir).map(Some)
    }
}
