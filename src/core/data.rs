use std::fs;
use chrono::Datelike;
use rfd::FileDialog;
use serde::{Deserialize, Serialize};
use crate::core::entry::{Date, Entry};
use crate::core::i18n::{I18n, Language};

pub struct DataManager;

#[derive(Serialize, Deserialize)]
struct JsonExportEnvelope {
    version: u32,
    entries: Vec<Entry>,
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
            let envelope = JsonExportEnvelope {
                version: 1,
                entries: entries.to_vec(),
            };
            serde_json::to_string_pretty(&envelope)
                .map_err(|e| format!("JSON serialization error: {e}"))?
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
            if let Ok(env) = serde_json::from_str::<JsonExportEnvelope>(&file_content) {
                return Ok(Some(env.entries));
            }
            // Fallback for legacy flat JSON array
            #[derive(Deserialize)]
            struct LegacyJsonEntry {
                title: String,
                date: Date,
                content: String,
            }
            let legacy: Vec<LegacyJsonEntry> = serde_json::from_str(&file_content)
                .map_err(|e| format!("Invalid JSON format: {e}"))?;
            let entries = legacy
                .into_iter()
                .map(|je| Entry {
                    id: 0,
                    title: je.title,
                    date: je.date,
                    updated_at: None,
                    content: je.content,
                    voice_notes: Vec::new(),
                })
                .collect();
            Ok(Some(entries))
        } else {
            Ok(Some(parse_markdown_diary(&file_content)))
        }
    }
}

pub fn export_to_markdown(entries: &[Entry]) -> String {
    let mut md_output = String::new();
    for (idx, entry) in entries.iter().enumerate() {
        if idx > 0 {
            md_output.push_str("\n---\n\n");
        }
        md_output.push_str(&format!("<< {} >>\n\n", entry.date.get_date()));
        if !entry.title.trim().is_empty() {
            md_output.push_str(&format!("# {}\n\n", entry.title.trim()));
        }
        md_output.push_str(entry.content.trim());
        md_output.push('\n');
    }
    md_output
}

/// Parses Markdown/text diaries with flexible header formats such as:
/// `<< **30 серпня 2025 року** >>`, `<< ***25 вересня 2026 року, 19:45.*** >>`,
/// `<***<12 березня 2026 року, 16:56***>>`, `<< ***23 вересня, 22:27*** >>`,
/// or standard `<< 2026-03-15 14:20 >>`.
pub fn parse_markdown_diary(input: &str) -> Vec<Entry> {
    let mut entries = Vec::new();
    let mut current_date: Option<Date> = None;
    let mut current_lines: Vec<&str> = Vec::new();
    let mut last_known_year: Option<u16> = None;

    for raw_line in input.lines() {
        let trimmed = raw_line.trim();
        if let Some(date) = try_parse_header_line(trimmed, last_known_year) {
            if let Some(prev_date) = current_date.take() {
                if let Some(entry) = finalize_entry(prev_date, &current_lines) {
                    entries.push(entry);
                }
            }
            last_known_year = Some(date.year);
            current_date = Some(date);
            current_lines.clear();
        } else if current_date.is_some() {
            current_lines.push(raw_line);
        }
    }

    if let Some(prev_date) = current_date {
        if let Some(entry) = finalize_entry(prev_date, &current_lines) {
            entries.push(entry);
        }
    }

    entries
}

fn finalize_entry(date: Date, lines: &[&str]) -> Option<Entry> {
    // Trim leading/trailing empty lines and diary separator lines (---, ----, ***)
    let mut start = 0;
    let mut end = lines.len();

    while start < end && is_separator_or_empty(lines[start]) {
        start += 1;
    }
    while end > start && is_separator_or_empty(lines[end - 1]) {
        end -= 1;
    }

    let slice = &lines[start..end];
    if slice.is_empty() {
        return None;
    }

    // Check if the body is uniformly blockquote-wrapped (e.g., lines starting with '>')
    let non_empty: Vec<&str> = slice.iter().copied().filter(|l| !l.trim().is_empty()).collect();
    let quoted_count = non_empty
        .iter()
        .filter(|l| l.trim_start().starts_with('>'))
        .count();
    let first_quoted = non_empty
        .first()
        .map(|l| l.trim_start().starts_with('>'))
        .unwrap_or(false);
    let strip_quotes = first_quoted && (quoted_count == non_empty.len() || quoted_count * 10 >= non_empty.len() * 6);

    let cleaned_lines: Vec<String> = slice
        .iter()
        .map(|line| {
            let trimmed_start = line.trim_start();
            if strip_quotes && trimmed_start.starts_with('>') {
                let after = &trimmed_start[1..];
                after.strip_prefix(' ').unwrap_or(after).trim_end().to_string()
            } else {
                line.trim_end().to_string()
            }
        })
        .collect();

    // Extract optional `# Title` on first line
    let mut title = String::new();
    let content = if let Some(first) = cleaned_lines.first() {
        if let Some(t) = first.strip_prefix("# ") {
            title = t.trim().to_string();
            cleaned_lines[1..]
                .join("\n")
                .trim()
                .to_string()
        } else {
            cleaned_lines.join("\n").trim().to_string()
        }
    } else {
        String::new()
    };

    if title.is_empty() && content.is_empty() {
        return None;
    }

    Some(Entry {
        id: 0,
        title,
        date,
        updated_at: None,
        content,
        voice_notes: Vec::new(),
    })
}

fn is_separator_or_empty(line: &str) -> bool {
    let t = line.trim();
    if t.is_empty() {
        return true;
    }
    if t.len() >= 3 && (t.chars().all(|c| c == '-') || t.chars().all(|c| c == '=')) {
        return true;
    }
    false
}

/// Checks if a single line is an entry date header like `<< ... >>` or `<***<...***>>`
fn try_parse_header_line(line: &str, fallback_year: Option<u16>) -> Option<Date> {
    if !line.starts_with('<') || !line.ends_with('>') {
        return None;
    }

    // Find opening delimiter: `<<` or `<***<`
    let after_first_lt = &line[1..];
    let second_lt_pos = after_first_lt.find('<')?;
    // Only allow spaces or `*` between the two `<`
    if !after_first_lt[..second_lt_pos]
        .chars()
        .all(|c| c == '*' || c.is_whitespace())
    {
        return None;
    }
    let inner_start = 1 + second_lt_pos + 1;

    // Find closing delimiter: `>>` or `>***>`
    let before_last_gt = &line[..line.len() - 1];
    let second_gt_pos = before_last_gt.rfind('>')?;
    if !before_last_gt[second_gt_pos + 1..]
        .chars()
        .all(|c| c == '*' || c.is_whitespace())
    {
        return None;
    }
    if second_gt_pos <= inner_start {
        return None;
    }

    let inner = &line[inner_start..second_gt_pos];
    parse_date_string(inner, fallback_year)
}

pub fn parse_date_string(raw: &str, fallback_year: Option<u16>) -> Option<Date> {
    let cleaned = raw
        .replace('*', " ")
        .replace('_', " ")
        .trim()
        .to_string();

    if cleaned.is_empty() {
        return None;
    }

    // 1. Check ISO format: YYYY-MM-DD [HH:MM] or YYYY.MM.DD [HH:MM]
    if let Some(iso) = try_parse_iso_like(&cleaned) {
        return Some(iso);
    }

    // 2. Natural-language format with month name (Ukrainian / Polish / English / Russian)
    let mut month: Option<u16> = None;
    let mut hour: u16 = 0;
    let mut minute: u16 = 0;
    let mut year: Option<u16> = None;
    let mut day: Option<u16> = None;

    for token in cleaned.split(|c: char| c.is_whitespace() || c == ',') {
        let t = token.trim_matches(|c: char| c == '.' || c == ',' || c == ';' || c == '(' || c == ')');
        if t.is_empty() {
            continue;
        }

        // Time token HH:MM
        if let Some((h_str, m_str)) = t.split_once(':') {
            if let (Ok(h), Ok(m)) = (h_str.parse::<u16>(), m_str.parse::<u16>()) {
                if h <= 23 && m <= 59 {
                    hour = h;
                    minute = m;
                    continue;
                }
            }
        }

        // Month word
        if month.is_none() {
            if let Some(m) = parse_month_word(t) {
                month = Some(m);
                continue;
            }
        }

        // Numeric year or day
        if let Ok(num) = t.parse::<u16>() {
            if (1900..=2100).contains(&num) && year.is_none() {
                year = Some(num);
            } else if (1..=31).contains(&num) && day.is_none() {
                day = Some(num);
            }
        }
    }

    let m = month?;
    let d = day?;
    let y = year.unwrap_or_else(|| fallback_year.unwrap_or_else(|| chrono::Local::now().year() as u16));

    Some(Date::new(y, m, d, hour, minute))
}

fn try_parse_iso_like(s: &str) -> Option<Date> {
    let mut tokens = s.split_whitespace();
    let date_part = tokens.next()?;
    let sep = if date_part.contains('-') {
        '-'
    } else if date_part.contains('.') {
        '.'
    } else if date_part.contains('/') {
        '/'
    } else {
        return None;
    };

    let nums: Vec<u16> = date_part
        .split(sep)
        .filter_map(|p| p.trim_matches('.').parse::<u16>().ok())
        .collect();
    if nums.len() != 3 {
        return None;
    }

    let (year, month, day) = if nums[0] >= 1900 {
        (nums[0], nums[1], nums[2])
    } else if nums[2] >= 1900 {
        (nums[2], nums[1], nums[0])
    } else {
        return None;
    };

    if !(1..=12).contains(&month) || !(1..=31).contains(&day) {
        return None;
    }

    let (mut hour, mut minute) = (0, 0);
    if let Some(time_part) = tokens.next() {
        let clean_time = time_part.trim_matches(|c: char| !c.is_numeric() && c != ':');
        if let Some((h, m)) = clean_time.split_once(':') {
            if let (Ok(hh), Ok(mm)) = (h.parse::<u16>(), m.parse::<u16>()) {
                hour = hh;
                minute = mm;
            }
        }
    }

    Some(Date::new(year, month, day, hour, minute))
}

fn parse_month_word(word: &str) -> Option<u16> {
    let w = word.to_lowercase();
    match w.as_str() {
        // Ukrainian (genitive + nominative)
        "січня" | "січень" | "января" | "январь" | "stycznia" | "styczeń" | "january" | "jan" => Some(1),
        "лютого" | "лютий" | "февраля" | "февраль" | "lutego" | "luty" | "february" | "feb" => Some(2),
        "березня" | "березень" | "марта" | "март" | "marca" | "marzec" | "march" | "mar" => Some(3),
        "квітня" | "квітень" | "апреля" | "апрель" | "kwietnia" | "kwiecień" | "april" | "apr" => Some(4),
        "травня" | "травень" | "мая" | "май" | "maja" | "maj" | "may" => Some(5),
        "червня" | "червень" | "июня" | "июнь" | "czerwca" | "czerwiec" | "june" | "jun" => Some(6),
        "липня" | "липень" | "июля" | "июль" | "lipca" | "lipiec" | "july" | "jul" => Some(7),
        "серпня" | "серпень" | "августа" | "август" | "sierpnia" | "sierpień" | "august" | "aug" => Some(8),
        "вересня" | "вересень" | "сентября" | "сентябрь" | "września" | "wrzesień" | "september" | "sep" | "sept" => Some(9),
        "жовтня" | "жовтень" | "октября" | "октябрь" | "października" | "październik" | "october" | "oct" => Some(10),
        "листопада" | "листопад" | "ноября" | "ноябрь" | "listopada" | "listopad" | "november" | "nov" => Some(11),
        "грудня" | "грудень" | "декабря" | "декабрь" | "grudnia" | "grudzień" | "december" | "dec" => Some(12),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_real_journal_date_variants() {
        assert_eq!(
            parse_date_string("**30 серпня 2025 року**", None),
            Some(Date::new(2025, 8, 30, 0, 0))
        );
        assert_eq!(
            parse_date_string("**28 лютого 2026 року, 20:34**", None),
            Some(Date::new(2026, 2, 28, 20, 34))
        );
        assert_eq!(
            parse_date_string("***26 квітня 2026 року 07:48***", None),
            Some(Date::new(2026, 4, 26, 7, 48))
        );
        assert_eq!(
            parse_date_string("***23 вересня, 22:27***", Some(2026)),
            Some(Date::new(2026, 9, 23, 22, 27))
        );
        assert_eq!(
            parse_date_string("***25 вересня 2026 року, 19:45.***", None),
            Some(Date::new(2026, 9, 25, 19, 45))
        );
        assert_eq!(
            parse_date_string("2026-03-15 14:20", None),
            Some(Date::new(2026, 3, 15, 14, 20))
        );
        assert_eq!(parse_date_string("просто текст без дат", None), None);
    }

    #[test]
    fn test_parse_real_markdown_diary_edge_cases() {
        let sample = r#"----

<< **30 серпня 2025 року** >>

>Перший абзац.
>Код із << 20 не має розбивати запис.

---

<***<12 березня 2026 року, 16:56***>>

> Запис із битим маркером кутових дужок.

---

<< ***23 вересня, 22:27*** >>

> Запис без року, який наслідує 2026 рік.

---

<< 2026-09-25 19:45 >>

# Окремий заголовок

Звичайний текст.
"#;

        let entries = parse_markdown_diary(sample);
        assert_eq!(entries.len(), 4);

        assert_eq!(entries[0].date, Date::new(2025, 8, 30, 0, 0));
        assert!(entries[0].title.is_empty());
        assert!(entries[0].content.contains("<< 20"));
        assert!(!entries[0].content.starts_with('>'));
        assert!(!entries[0].content.contains("---"));

        assert_eq!(entries[1].date, Date::new(2026, 3, 12, 16, 56));
        assert_eq!(entries[1].content, "Запис із битим маркером кутових дужок.");

        assert_eq!(entries[2].date, Date::new(2026, 9, 23, 22, 27));
        assert_eq!(entries[3].date, Date::new(2026, 9, 25, 19, 45));
        assert_eq!(entries[3].title, "Окремий заголовок");
        assert_eq!(entries[3].content, "Звичайний текст.");
    }

    #[test]
    fn test_markdown_roundtrip() {
        let original = vec![
            Entry {
                id: 1,
                title: "Тест".to_string(),
                date: Date::new(2026, 5, 10, 9, 5),
                updated_at: None,
                content: "Рядок 1\nРядок 2".to_string(),
                voice_notes: Vec::new(),
            },
            Entry {
                id: 2,
                title: String::new(),
                date: Date::new(2026, 5, 10, 18, 30),
                updated_at: None,
                content: "Без заголовка".to_string(),
                voice_notes: Vec::new(),
            },
        ];
        let exported = export_to_markdown(&original);
        let parsed = parse_markdown_diary(&exported);
        assert_eq!(parsed.len(), 2);
        assert_eq!(parsed[0].title, "Тест");
        assert_eq!(parsed[0].date, original[0].date);
        assert_eq!(parsed[0].content, original[0].content);
        assert!(parsed[1].title.is_empty());
        assert_eq!(parsed[1].content, "Без заголовка");
    }
}
