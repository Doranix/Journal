//! Desktop file-dialog wrappers for scoped Export (with forced extension) and multi-file Import.

use std::fs;
use std::path::PathBuf;

use rfd::FileDialog;

use journal_core::data::{export_to_json, export_to_markdown};
use journal_core::entry::Entry;
use journal_core::i18n::{I18n, Language};
use journal_core::importers::{
    ExportFileFormat, ensure_extension, export_entries_as_separate_files, import_auto_from_paths,
    import_markdown_folder, suggested_export_filename,
};
use journal_core::pdf::export_entries_to_pdf;

use crate::ui::design::fonts::{
    LORA_BOLD_BYTES, LORA_BOLD_ITALIC_BYTES, LORA_ITALIC_BYTES, LORA_REGULAR_BYTES,
};

pub struct DataManager;

impl DataManager {
    /// Exports `entries` in the explicitly chosen `format`, either as a single combined file
    /// (with guaranteed automatic extension) or as one file per entry inside a chosen folder.
    pub fn export_entries_with_options(
        entries: &[Entry],
        scope_label: &str,
        format: ExportFileFormat,
        separate_files: bool,
        lang: Language,
    ) -> Result<bool, String> {
        if entries.is_empty() {
            return Err(I18n::MsgNoEntries.tr(lang).to_string());
        }
        let dialog_title = format!("{} - {}", I18n::AppTitle.tr(lang), I18n::BtnExport.tr(lang));

        if separate_files {
            let Some(dir) = FileDialog::new().set_title(&dialog_title).pick_folder() else {
                return Ok(false);
            };
            let fonts = if format == ExportFileFormat::Pdf {
                Some((
                    LORA_REGULAR_BYTES,
                    LORA_BOLD_BYTES,
                    LORA_ITALIC_BYTES,
                    LORA_BOLD_ITALIC_BYTES,
                ))
            } else {
                None
            };
            export_entries_as_separate_files(entries, format, &dir, lang, fonts)?;
            return Ok(true);
        }

        let ext = format.extension();
        let filter_name = match format {
            ExportFileFormat::Pdf => "Archival PDF (Lora)",
            ExportFileFormat::Markdown => "Markdown Diary",
            ExportFileFormat::Json => "JSON Backup",
        };
        let default_name = suggested_export_filename(scope_label, ext);

        let Some(mut path) = FileDialog::new()
            .set_title(&dialog_title)
            .add_filter(filter_name, &[ext])
            .set_file_name(&default_name)
            .save_file()
        else {
            return Ok(false);
        };

        // Linux XDG Portal / GTK save dialogs often omit extensions if user types a bare name.
        ensure_extension(&mut path, ext);

        match format {
            ExportFileFormat::Pdf => {
                let cover_title = if scope_label.trim().is_empty() {
                    I18n::AppTitle.tr(lang)
                } else {
                    scope_label.trim()
                };
                let pdf_bytes = export_entries_to_pdf(
                    entries,
                    cover_title,
                    lang,
                    LORA_REGULAR_BYTES,
                    LORA_BOLD_BYTES,
                    LORA_ITALIC_BYTES,
                    LORA_BOLD_ITALIC_BYTES,
                )?;
                fs::write(&path, pdf_bytes)
                    .map_err(|e| format!("Failed to write PDF file: {e}"))?;
            }
            ExportFileFormat::Json => {
                let data = export_to_json(entries)?;
                fs::write(&path, data).map_err(|e| format!("Failed to write JSON file: {e}"))?;
            }
            ExportFileFormat::Markdown => {
                let data = export_to_markdown(entries);
                fs::write(&path, data)
                    .map_err(|e| format!("Failed to write Markdown file: {e}"))?;
            }
        }
        Ok(true)
    }

    /// Picks one or more files (Journal JSON/MD, Day One, Diarium, Journey, `.md`) for Import Preview.
    pub fn pick_import_files(lang: Language) -> Result<Option<(String, Vec<Entry>)>, String> {
        let dialog_title = format!("{} - {}", I18n::AppTitle.tr(lang), I18n::BtnImport.tr(lang));
        let Some(paths) = FileDialog::new()
            .set_title(&dialog_title)
            .add_filter(
                "Journal / Day One / Diarium / Journey / Markdown",
                &["json", "zip", "md", "txt"],
            )
            .pick_files()
        else {
            return Ok(None);
        };
        if paths.is_empty() {
            return Ok(None);
        }
        Self::parse_import_paths(&paths).map(Some)
    }

    /// Picks a Markdown folder (Obsidian / Logseq / Journal `.md` export) for Import Preview.
    pub fn pick_import_folder(lang: Language) -> Result<Option<(String, Vec<Entry>)>, String> {
        let dialog_title = format!(
            "{} - {}",
            I18n::AppTitle.tr(lang),
            I18n::BtnImportFolder.tr(lang)
        );
        let Some(dir) = FileDialog::new().set_title(&dialog_title).pick_folder() else {
            return Ok(None);
        };
        let label = dir
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("folder")
            .to_string();
        let entries = import_markdown_folder(&dir)?;
        Ok(Some((label, entries)))
    }

    /// Parses one or more dropped or picked paths into `(display_label, entries)` for preview.
    pub fn parse_import_paths(paths: &[PathBuf]) -> Result<(String, Vec<Entry>), String> {
        let label = if paths.len() == 1 {
            paths[0]
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or("backup")
                .to_string()
        } else {
            format!("{} files", paths.len())
        };
        let entries = import_auto_from_paths(paths)?;
        Ok((label, entries))
    }
}
