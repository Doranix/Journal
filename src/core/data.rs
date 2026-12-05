use std::fs;
use rfd::FileDialog;
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use crate::core::entry::{Date, Entry};
use crate::core::i18n::{I18n, Language};

pub struct DataManager;

pub const EXPORT_FORMAT_VERSION: u32 = 2;

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct JsonExportEnvelope {
    pub version: u32,
    pub exported_at: Date,
    pub entries_count: usize,
    pub entries: Vec<Entry>,
}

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

pub fn export_to_json(entries: &[Entry]) -> Result<String, String> {
    let envelope = JsonExportEnvelope {
        version: EXPORT_FORMAT_VERSION,
        exported_at: Date::now(),
        entries_count: entries.len(),
        entries: entries.to_vec(),
    };
    serde_json::to_string_pretty(&envelope).map_err(|e| format!("JSON serialization error: {e}"))
}

pub fn parse_json_export(input: &str) -> Result<Vec<Entry>, String> {
    let envelope: JsonExportEnvelope = serde_json::from_str(input)
        .map_err(|e| format!("Invalid v2 JSON export file (truncated or corrupted): {e}"))?;

    if envelope.entries.len() != envelope.entries_count {
        return Err(format!(
            "Integrity check failed: header declares {} entries, but file contains {} (file may have been truncated during copy)",
            envelope.entries_count,
            envelope.entries.len()
        ));
    }

    let entries = envelope
        .entries
        .into_iter()
        .map(|mut e| {
            if e.id.is_nil() {
                e.id = Uuid::now_v7();
            }
            e
        })
        .collect();

    Ok(entries)
}

pub fn export_to_markdown(entries: &[Entry]) -> String {
    let exported_at = Date::now().to_iso8601();
    let mut md = String::new();
    md.push_str("---\n");
    md.push_str(&format!("version: {EXPORT_FORMAT_VERSION}\n"));
    md.push_str(&format!("exported_at: {exported_at}\n"));
    md.push_str(&format!("entries_count: {}\n", entries.len()));
    md.push_str("---\n\n");

    for (idx, entry) in entries.iter().enumerate() {
        if idx > 0 {
            md.push_str("\n---\n\n");
        }
        md.push_str(&format!("<< {} >>\n", entry.date.to_iso8601()));
        md.push_str(&format!("<!-- id: {} -->\n", entry.id));
        if let Some(updated) = entry.updated_at {
            md.push_str(&format!("<!-- updated_at: {} -->\n", updated.to_iso8601()));
        }
        md.push('\n');
        if !entry.title.trim().is_empty() {
            md.push_str(&format!("# {}\n\n", entry.title.trim()));
        }
        md.push_str(entry.content.trim());
        md.push('\n');
    }

    md
}

pub fn parse_markdown_export(input: &str) -> Result<Vec<Entry>, String> {
    let trimmed = input.trim_start_matches('\u{feff}');
    let rest = trimmed
        .strip_prefix("---\n")
        .or_else(|| trimmed.strip_prefix("---\r\n"))
        .ok_or_else(|| {
            "Missing YAML integrity frontmatter (exported_at / entries_count) in Markdown export"
                .to_string()
        })?;

    let mut frontmatter_end = None;
    let mut offset = 0usize;
    for line in rest.split_inclusive('\n') {
        let stripped = line.trim();
        if stripped == "---" {
            frontmatter_end = Some((offset, offset + line.len()));
            break;
        }
        offset += line.len();
    }

    let (fm_end, body_start) = frontmatter_end
        .ok_or_else(|| "Unterminated YAML frontmatter in Markdown export".to_string())?;
    let frontmatter = &rest[..fm_end];
    let body = &rest[body_start..];

    let mut exported_at_valid = false;
    let mut expected_count: Option<usize> = None;

    for line in frontmatter.lines() {
        if let Some((k, v)) = line.split_once(':') {
            let key = k.trim();
            let val = v.trim();
            match key {
                "exported_at" => {
                    if Date::parse_iso8601(val).is_some() {
                        exported_at_valid = true;
                    }
                }
                "entries_count" => {
                    expected_count = val.parse::<usize>().ok();
                }
                _ => {}
            }
        }
    }

    if !exported_at_valid {
        return Err("Missing or invalid 'exported_at' ISO-8601 timestamp in Markdown export".to_string());
    }
    let expected_count = expected_count
        .ok_or_else(|| "Missing or invalid 'entries_count' in Markdown export".to_string())?;

    let mut entries = Vec::new();
    let mut current_date: Option<Date> = None;
    let mut current_lines: Vec<&str> = Vec::new();

    for raw_line in body.lines() {
        let t = raw_line.trim();
        if let Some(date) = parse_md_entry_header(t) {
            if let Some(prev_date) = current_date.take() {
                if let Some(entry) = finalize_md_entry(prev_date, &current_lines) {
                    entries.push(entry);
                }
            }
            current_date = Some(date);
            current_lines.clear();
        } else if current_date.is_some() {
            current_lines.push(raw_line);
        }
    }

    if let Some(prev_date) = current_date {
        if let Some(entry) = finalize_md_entry(prev_date, &current_lines) {
            entries.push(entry);
        }
    }

    if entries.len() != expected_count {
        return Err(format!(
            "Integrity check failed: header declares {} entries, but file contains {} (file may have been truncated during copy)",
            expected_count,
            entries.len()
        ));
    }

    Ok(entries)
}

fn parse_md_entry_header(line: &str) -> Option<Date> {
    let inner = line.strip_prefix("<<")?.strip_suffix(">>")?.trim();
    Date::parse_iso8601(inner)
}

fn finalize_md_entry(date: Date, lines: &[&str]) -> Option<Entry> {
    let mut id: Option<Uuid> = None;
    let mut updated_at: Option<Date> = None;
    let mut body_lines: Vec<&str> = Vec::new();

    for &line in lines {
        let t = line.trim();
        if let Some(rest) = t.strip_prefix("<!-- id:").and_then(|s| s.strip_suffix("-->")) {
            if let Ok(parsed) = Uuid::parse_str(rest.trim()) {
                id = Some(parsed);
                continue;
            }
        }
        if let Some(rest) = t
            .strip_prefix("<!-- updated_at:")
            .and_then(|s| s.strip_suffix("-->"))
        {
            if let Some(dt) = Date::parse_iso8601(rest.trim()) {
                updated_at = Some(dt);
                continue;
            }
        }
        body_lines.push(line);
    }

    let mut start = 0;
    let mut end = body_lines.len();
    while start < end && is_separator_or_empty(body_lines[start]) {
        start += 1;
    }
    while end > start && is_separator_or_empty(body_lines[end - 1]) {
        end -= 1;
    }

    let slice = &body_lines[start..end];
    let mut title = String::new();
    let content = if let Some(first) = slice.first() {
        if let Some(t) = first.trim().strip_prefix("# ") {
            title = t.trim().to_string();
            slice[1..].join("\n").trim().to_string()
        } else {
            slice.join("\n").trim().to_string()
        }
    } else {
        String::new()
    };

    Some(Entry {
        id: id.unwrap_or_else(Uuid::now_v7),
        title,
        date,
        updated_at,
        content,
    })
}

fn is_separator_or_empty(line: &str) -> bool {
    let t = line.trim();
    t.is_empty() || (t.len() >= 3 && t.chars().all(|c| c == '-'))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_json_export_roundtrip_and_integrity_check() {
        let entries = vec![
            Entry {
                id: Uuid::now_v7(),
                title: "Morning reflection".to_string(),
                date: Date::parse_iso8601("2026-12-05T08:15:30+01:00").unwrap(),
                updated_at: Some(Date::parse_iso8601("2026-12-05T08:20:00+01:00").unwrap()),
                content: "Some **Markdown** text.".to_string(),
            },
            Entry {
                id: Uuid::now_v7(),
                title: String::new(),
                date: Date::parse_iso8601("2026-12-05T19:28:00+01:00").unwrap(),
                updated_at: None,
                content: "Second entry without a title.".to_string(),
            },
        ];

        let json = export_to_json(&entries).unwrap();
        assert!(json.contains("\"exported_at\""));
        assert!(json.contains("\"entries_count\": 2"));
        assert!(json.contains("\"2026-12-05T19:28:00+01:00\""));

        let parsed = parse_json_export(&json).unwrap();
        assert_eq!(parsed, entries);

        // Simulate mismatch / truncated export metadata
        let tampered = json.replace("\"entries_count\": 2", "\"entries_count\": 3");
        let err = parse_json_export(&tampered).unwrap_err();
        assert!(err.contains("Integrity check failed"));
    }

    #[test]
    fn test_markdown_export_roundtrip_and_integrity_check() {
        let entries = vec![
            Entry {
                id: Uuid::now_v7(),
                title: "Travel Note".to_string(),
                date: Date::parse_iso8601("2026-12-05T19:28:00+01:00").unwrap(),
                updated_at: Some(Date::parse_iso8601("2026-12-05T19:30:45+01:00").unwrap()),
                content: "Line 1\n\n- bullet".to_string(),
            },
            Entry {
                id: Uuid::now_v7(),
                title: String::new(),
                date: Date::parse_iso8601("2026-12-05T21:10:05+02:00").unwrap(),
                updated_at: None,
                content: "Untitled entry across timezones.".to_string(),
            },
        ];

        let md = export_to_markdown(&entries);
        assert!(md.contains("exported_at:"));
        assert!(md.contains("entries_count: 2"));

        let parsed = parse_markdown_export(&md).unwrap();
        assert_eq!(parsed.len(), 2);
        assert_eq!(parsed[0].id, entries[0].id);
        assert_eq!(parsed[0].title, "Travel Note");
        assert_eq!(parsed[0].date, entries[0].date);
        assert_eq!(parsed[0].updated_at, entries[0].updated_at);
        assert_eq!(parsed[1].title, "");
        assert_eq!(parsed[1].date.to_iso8601(), "2026-12-05T21:10:05+02:00");

        // Truncated Markdown file missing the second entry must fail integrity check
        let cut_pos = md.rfind("\n---\n\n").unwrap();
        let truncated = &md[..cut_pos];
        let err = parse_markdown_export(truncated).unwrap_err();
        assert!(err.contains("Integrity check failed"));
    }
}
