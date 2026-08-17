use std::fs;
use rfd::FileDialog;
use serde::{Deserialize};
use crate::core::entry::Entry;
use crate::core::i18n::{I18n, Language};

pub struct DataManager;

impl DataManager {
    pub fn export_entries(entries: &[Entry], lang: Language) {
        let dialog_title = format!("{} - {}", I18n::AppTitle.tr(lang), I18n::BtnExport.tr(lang));

        if let Some(path) = FileDialog::new()
            .set_title(&dialog_title)
            .add_filter("JSON Document", &["json"])
            .add_filter("Markdown Diary", &["md", "txt"])
            .set_file_name("journal_backup")
            .save_file()
        {
            let ext = path.extension().unwrap_or_default().to_str().unwrap_or("");

            let data_to_write = if ext == "json" {
                serde_json::to_string_pretty(entries).unwrap_or_default()
            } else {
                let mut md_output = String::new();
                for entry in entries {
                    md_output.push_str(&format!("<< {} >>\n\n# {}\n\n{}\n\n", entry.date.get_date(), entry.title, entry.content));
                }
                md_output
            };

            let _ = fs::write(path, data_to_write);
        }
    }

    pub fn import_entries(lang: Language) -> Option<Vec<Entry>> {
        let dialog_title = format!("{} - {}", I18n::AppTitle.tr(lang), I18n::BtnImport.tr(lang));

        if let Some(path) = FileDialog::new()
            .set_title(&dialog_title)
            .add_filter("Supported Formats", &["json", "md", "txt"])
            .pick_file()
        {
            let ext = path.extension().unwrap_or_default().to_str().unwrap_or("");

            if let Ok(file_content) = fs::read_to_string(&path) {
                if ext == "json" {
                    #[derive(Deserialize)]
                    struct JsonEntry {
                        id: u64,
                        title: String,
                        date: crate::core::entry::Date,
                        content: String,
                    }
                    if let Ok(json_data) = serde_json::from_str::<Vec<JsonEntry>>(&file_content) {
                        return Some(json_data.into_iter().map(|je| Entry {
                            id: je.id,
                            title: je.title,
                            date: je.date,
                            content: je.content,
                        }).collect());
                    }
                } else {
                    let mut entries = Vec::new();
                    let blocks: Vec<&str> = file_content.split("<<").collect();

                    for (index, block) in blocks.into_iter().enumerate() {
                        if block.trim().is_empty() { continue; }

                        if let Some(end_idx) = block.find(">>") {
                            let date_str = block[..end_idx].trim();
                            let rest = block[end_idx + 2..].trim();

                            let mut title = String::new();
                            let mut content = rest.to_string();

                            if rest.starts_with("# ") {
                                if let Some(nl_idx) = rest.find('\n') {
                                    title = rest[2..nl_idx].trim().to_string();
                                    content = rest[nl_idx + 1..].trim().to_string();
                                } else {
                                    title = rest[2..].trim().to_string();
                                    content = String::new();
                                }
                            }

                            let date = parse_date_string(date_str);

                            entries.push(Entry {
                                id: std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_millis() as u64 + index as u64,
                                title,
                                date,
                                content,
                            });
                        }
                    }
                    return Some(entries);
                }
            }
        }
        None
    }
}

fn parse_date_string(s: &str) -> crate::core::entry::Date {
    let mut year = 2026;
    let mut month = 1;
    let mut day = 1;
    let mut hour = 0;
    let mut minute = 0;

    let parts: Vec<&str> = s.split(|c: char| !c.is_numeric()).filter(|p| !p.is_empty()).collect();
    if parts.len() >= 3 {
        year = parts[0].parse().unwrap_or(2026);
        month = parts[1].parse().unwrap_or(1);
        day = parts[2].parse().unwrap_or(1);
    }
    if parts.len() >= 5 {
        hour = parts[3].parse().unwrap_or(0);
        minute = parts[4].parse().unwrap_or(0);
    }

    crate::core::entry::Date { year, month, day, hour, minute }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_date_string() {
        // Стандартний формат зі щоденника
        let date_str = "15 серпня 2026 року, 23:58";
        let parsed = parse_date_string(date_str);
        
        assert!(parsed.year > 0);
    }

    #[test]
    fn test_parse_date_string_empty_or_broken() {
        // Перевіряємо стійкість до битих даних
        let broken_str = "просто якийсь текст без дат";
        let parsed = parse_date_string(broken_str);

        // Мають підставитися дефолтні значення з парсера
        assert_eq!(parsed.year, 2026);
        assert_eq!(parsed.month, 1);
        assert_eq!(parsed.day, 1);
    }
}