use std::fs;
use std::io::{Cursor, Read};
use std::path::{Path, PathBuf};

use chrono::{DateTime, Local, TimeZone};
use serde::Deserialize;
use uuid::Uuid;

use crate::data::{export_to_json, parse_json_export, parse_markdown_export};
use crate::entry::{Date, Entry, merge_tags, normalize_notebook, tags_from_storage, tags_to_storage};
use crate::i18n::Language;
use crate::pdf::export_entries_to_pdf;

/// Export output format chosen explicitly by the user before saving.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExportFileFormat {
    Pdf,
    Markdown,
    Json,
}

impl ExportFileFormat {
    pub fn extension(&self) -> &'static str {
        match self {
            ExportFileFormat::Pdf => "pdf",
            ExportFileFormat::Markdown => "md",
            ExportFileFormat::Json => "json",
        }
    }
}

/// Ensures `path` carries the expected extension (case-insensitive), appending it when absent
/// or mismatched (fixes Linux XDG Portal / GTK save dialogs that drop extensions).
pub fn ensure_extension(path: &mut PathBuf, ext: &str) {
    let clean_ext = ext.trim_start_matches('.');
    let matches = path
        .extension()
        .and_then(|e| e.to_str())
        .map(|e| e.eq_ignore_ascii_case(clean_ext))
        .unwrap_or(false);
    if !matches {
        let mut os = path.as_os_str().to_os_string();
        os.push(".");
        os.push(clean_ext);
        *path = PathBuf::from(os);
    }
}

/// Builds a clean default export filename with automatic extension, e.g. `Читання_2026-12-12.pdf`.
pub fn suggested_export_filename(scope_label: &str, ext: &str) -> String {
    let date = Date::now().date_input_value();
    let slug = slugify(scope_label);
    let prefix = if slug.is_empty() { "journal" } else { &slug };
    format!("{prefix}_{date}.{}", ext.trim_start_matches('.'))
}

/// Imports entries from multiple selected files and/or folders in one operation.
pub fn import_auto_from_paths(paths: &[PathBuf]) -> Result<Vec<Entry>, String> {
    let mut all = Vec::new();
    let mut last_err: Option<String> = None;
    for path in paths {
        match import_auto_from_path(path) {
            Ok(entries) => all.extend(entries),
            Err(e) => last_err = Some(e),
        }
    }
    if all.is_empty() {
        return Err(last_err.unwrap_or_else(|| "No supported entries found".to_string()));
    }
    Ok(all)
}

/// Exports each entry into its own file (`Markdown`, `Json`, or `Pdf`) inside `dest_dir`.
pub fn export_entries_as_separate_files(
    entries: &[Entry],
    format: ExportFileFormat,
    dest_dir: &Path,
    lang: Language,
    fonts: Option<(&[u8], &[u8], &[u8], &[u8])>,
) -> Result<usize, String> {
    if format == ExportFileFormat::Markdown {
        return export_markdown_folder(entries, dest_dir);
    }
    fs::create_dir_all(dest_dir)
        .map_err(|e| format!("Failed to create export folder: {e}"))?;

    for entry in entries {
        let date_prefix = entry.date.date_input_value();
        let slug = slugify(&entry.title);
        let short_id = &entry.id.simple().to_string()[..8];
        let ext = format.extension();
        let filename = if slug.is_empty() {
            format!("{date_prefix}_{short_id}.{ext}")
        } else {
            format!("{date_prefix}_{slug}_{short_id}.{ext}")
        };

        match format {
            ExportFileFormat::Json => {
                let json = export_to_json(std::slice::from_ref(entry))?;
                fs::write(dest_dir.join(filename), json)
                    .map_err(|e| format!("Failed to write JSON file: {e}"))?;
            }
            ExportFileFormat::Pdf => {
                let Some((r, b, i, bi)) = fonts else {
                    return Err("PDF fonts not provided".to_string());
                };
                let title = if entry.title.trim().is_empty() {
                    entry.date.format_human(lang)
                } else {
                    entry.title.trim().to_string()
                };
                let pdf_bytes = export_entries_to_pdf(
                    std::slice::from_ref(entry),
                    &title,
                    lang,
                    r,
                    b,
                    i,
                    bi,
                )?;
                fs::write(dest_dir.join(filename), pdf_bytes)
                    .map_err(|e| format!("Failed to write PDF file: {e}"))?;
            }
            ExportFileFormat::Markdown => unreachable!(),
        }
    }
    Ok(entries.len())
}

/// Auto-detects and imports entries from a file path (Journal v2 JSON/MD, Day One JSON/ZIP,
/// Diarium JSON, Journey JSON/ZIP, or a folder of Markdown files like Obsidian/Logseq).
pub fn import_auto_from_path(path: &Path) -> Result<Vec<Entry>, String> {
    if path.is_dir() {
        return import_markdown_folder(path);
    }
    let filename = path
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("backup");
    let bytes = fs::read(path).map_err(|e| format!("Failed to read import file: {e}"))?;
    import_auto_from_bytes(filename, &bytes)
}

/// Auto-detects and imports entries from raw file bytes (works identically on Desktop and Android SAF).
pub fn import_auto_from_bytes(filename: &str, bytes: &[u8]) -> Result<Vec<Entry>, String> {
    let lower = filename.to_ascii_lowercase();
    if lower.ends_with(".zip") || bytes.starts_with(b"PK\x03\x04") {
        return import_zip_archive(bytes);
    }

    let text = std::str::from_utf8(bytes)
        .map_err(|_| "Import file is not valid UTF-8 text or ZIP archive".to_string())?;
    let trimmed = text.trim_start_matches('\u{feff}').trim();

    if trimmed.starts_with('{') || trimmed.starts_with('[') {
        // 1. Journal v2 native JSON envelope
        if let Ok(entries) = parse_json_export(trimmed) {
            return Ok(entries);
        }
        // 2. Day One JSON
        if let Ok(entries) = import_day_one_json(trimmed) {
            if !entries.is_empty() {
                return Ok(entries);
            }
        }
        // 3. Diarium JSON
        if let Ok(entries) = import_diarium_json(trimmed) {
            if !entries.is_empty() {
                return Ok(entries);
            }
        }
        // 4. Journey single JSON entry
        if let Ok(entry) = import_journey_entry_json(trimmed) {
            return Ok(vec![entry]);
        }
        // Re-run native parser to surface integrity-check errors if it was a corrupted Journal backup
        return parse_json_export(trimmed);
    }

    // Markdown: try strict Journal v2 integrity-checked export first, then single Obsidian/generic MD note
    if let Ok(entries) = parse_markdown_export(trimmed) {
        return Ok(entries);
    }
    if let Some(entry) = parse_single_markdown_note(filename, trimmed, None) {
        return Ok(vec![entry]);
    }
    parse_markdown_export(trimmed)
}

fn import_zip_archive(bytes: &[u8]) -> Result<Vec<Entry>, String> {
    let cursor = Cursor::new(bytes);
    let mut archive =
        zip::ZipArchive::new(cursor).map_err(|e| format!("Invalid ZIP archive: {e}"))?;

    let mut collected: Vec<Entry> = Vec::new();
    for idx in 0..archive.len() {
        let Ok(mut file) = archive.by_index(idx) else {
            continue;
        };
        if file.is_dir() {
            continue;
        }
        let name = file.name().to_string();
        let lower = name.to_ascii_lowercase();
        if !(lower.ends_with(".json") || lower.ends_with(".md")) {
            continue;
        }
        let mut content = String::new();
        if file.read_to_string(&mut content).is_err() {
            continue;
        }
        let trimmed = content.trim_start_matches('\u{feff}').trim();
        if lower.ends_with(".json") {
            if let Ok(entries) = parse_json_export(trimmed) {
                collected.extend(entries);
            } else if let Ok(entries) = import_day_one_json(trimmed) {
                collected.extend(entries);
            } else if let Ok(entries) = import_diarium_json(trimmed) {
                collected.extend(entries);
            } else if let Ok(entry) = import_journey_entry_json(trimmed) {
                collected.push(entry);
            }
        } else if lower.ends_with(".md") {
            if let Ok(entries) = parse_markdown_export(trimmed) {
                collected.extend(entries);
            } else if let Some(entry) = parse_single_markdown_note(&name, trimmed, None) {
                collected.push(entry);
            }
        }
    }

    if collected.is_empty() {
        return Err(
            "No supported journal entries found in ZIP (supports Day One, Journey, Diarium, Journal JSON/MD)"
                .to_string(),
        );
    }
    Ok(collected)
}

#[derive(Deserialize)]
struct DayOneRoot {
    entries: Vec<DayOneEntry>,
}

#[derive(Deserialize)]
struct DayOneEntry {
    #[serde(default)]
    uuid: Option<String>,
    #[serde(rename = "creationDate")]
    creation_date: String,
    #[serde(default, rename = "modifiedDate")]
    modified_date: Option<String>,
    #[serde(default)]
    text: String,
    #[serde(default)]
    starred: bool,
    #[serde(default)]
    tags: Vec<String>,
}

/// Imports entries from Day One JSON export format.
pub fn import_day_one_json(input: &str) -> Result<Vec<Entry>, String> {
    let root: DayOneRoot =
        serde_json::from_str(input).map_err(|e| format!("Not a Day One JSON export: {e}"))?;
    let mut out = Vec::with_capacity(root.entries.len());
    for item in root.entries {
        let date = Date::parse_flexible(&item.creation_date).unwrap_or_else(Date::now);
        let updated_at = item
            .modified_date
            .as_deref()
            .and_then(Date::parse_flexible);
        let (title, body) = split_leading_markdown_heading(&item.text);
        let id = item
            .uuid
            .as_deref()
            .and_then(|s| Uuid::parse_str(s).ok())
            .unwrap_or_else(Uuid::now_v7);
        let tags = merge_tags(&item.tags, &title, &body);
        out.push(Entry {
            id,
            title,
            date,
            updated_at,
            content: body,
            is_pinned: item.starred,
            tags,
            notebook: String::new(),
        });
    }
    Ok(out)
}

#[derive(Deserialize)]
#[serde(untagged)]
enum DiariumRoot {
    Array(Vec<DiariumEntry>),
    Wrapped { entries: Vec<DiariumEntry> },
}

#[derive(Deserialize)]
struct DiariumEntry {
    date: serde_json::Value,
    #[serde(default)]
    heading: String,
    #[serde(default)]
    text: String,
    #[serde(default)]
    html: String,
    #[serde(default)]
    tags: Vec<String>,
    #[serde(default)]
    starred: bool,
}

/// Imports entries from Diarium JSON export format (handling HTML or plain text).
pub fn import_diarium_json(input: &str) -> Result<Vec<Entry>, String> {
    let root: DiariumRoot =
        serde_json::from_str(input).map_err(|e| format!("Not a Diarium JSON export: {e}"))?;
    let items = match root {
        DiariumRoot::Array(v) => v,
        DiariumRoot::Wrapped { entries } => entries,
    };

    let mut out = Vec::with_capacity(items.len());
    for item in items {
        let Some(date) = parse_json_timestamp(&item.date) else {
            continue;
        };
        let raw_body = if !item.text.trim().is_empty() {
            item.text
        } else {
            strip_basic_html(&item.html)
        };
        let body = strip_basic_html(&raw_body);
        let title = item.heading.trim().to_string();
        let tags = merge_tags(&item.tags, &title, &body);
        out.push(Entry {
            id: Uuid::now_v7(),
            title,
            date,
            updated_at: None,
            content: body,
            is_pinned: item.starred,
            tags,
            notebook: String::new(),
        });
    }
    Ok(out)
}

#[derive(Deserialize)]
struct JourneyEntry {
    #[serde(default)]
    date_journal: Option<i64>,
    #[serde(default)]
    date_modified: Option<i64>,
    #[serde(default)]
    text: String,
    #[serde(default)]
    tags: Vec<String>,
}

/// Imports a single Journey entry JSON file (standard unit inside Journey ZIP backups).
pub fn import_journey_entry_json(input: &str) -> Result<Entry, String> {
    let item: JourneyEntry =
        serde_json::from_str(input).map_err(|e| format!("Not a Journey entry JSON: {e}"))?;
    let ms = item
        .date_journal
        .ok_or_else(|| "Missing date_journal in Journey entry".to_string())?;
    let date = date_from_epoch_ms(ms).ok_or_else(|| "Invalid Journey timestamp".to_string())?;
    let updated_at = item.date_modified.and_then(date_from_epoch_ms);
    let cleaned = strip_basic_html(&item.text);
    let (title, content) = split_leading_markdown_heading(&cleaned);
    let tags = merge_tags(&item.tags, &title, &content);
    Ok(Entry {
        id: Uuid::now_v7(),
        title,
        date,
        updated_at,
        content,
        is_pinned: false,
        tags,
        notebook: String::new(),
    })
}

/// Recursively imports `.md` files from a folder (Obsidian / Logseq / plain Markdown diaries).
pub fn import_markdown_folder(dir: &Path) -> Result<Vec<Entry>, String> {
    if !dir.is_dir() {
        return Err("Selected path is not a folder".to_string());
    }
    let mut entries = Vec::new();
    collect_markdown_recursive(dir, &mut entries)?;
    if entries.is_empty() {
        return Err("No Markdown (.md) notes found in folder".to_string());
    }
    Ok(entries)
}

fn collect_markdown_recursive(dir: &Path, out: &mut Vec<Entry>) -> Result<(), String> {
    let read_dir = fs::read_dir(dir).map_err(|e| format!("Cannot read directory: {e}"))?;
    for item in read_dir.filter_map(Result::ok) {
        let path = item.path();
        let name = item.file_name().to_string_lossy().into_owned();
        if name.starts_with('.') {
            continue;
        }
        if path.is_dir() {
            collect_markdown_recursive(&path, out)?;
        } else if path
            .extension()
            .and_then(|e| e.to_str())
            .map(|e| e.eq_ignore_ascii_case("md"))
            .unwrap_or(false)
        {
            if let Ok(content) = fs::read_to_string(&path) {
                let mtime_fallback = fs::metadata(&path)
                    .ok()
                    .and_then(|m| m.modified().ok())
                    .map(|st| {
                        let dt: DateTime<Local> = st.into();
                        Date(dt.fixed_offset())
                    });
                if let Some(entry) = parse_single_markdown_note(&name, &content, mtime_fallback) {
                    out.push(entry);
                }
            }
        }
    }
    Ok(())
}

/// Exports each entry as an individual Obsidian/Logseq-compatible `.md` file with YAML frontmatter.
pub fn export_markdown_folder(entries: &[Entry], dest_dir: &Path) -> Result<usize, String> {
    fs::create_dir_all(dest_dir)
        .map_err(|e| format!("Failed to create export folder: {e}"))?;

    for entry in entries {
        let date_prefix = entry.date.date_input_value();
        let slug = slugify(&entry.title);
        let short_id = &entry.id.simple().to_string()[..8];
        let filename = if slug.is_empty() {
            format!("{date_prefix}_{short_id}.md")
        } else {
            format!("{date_prefix}_{slug}_{short_id}.md")
        };

        let mut md = String::new();
        md.push_str("---\n");
        md.push_str(&format!("id: {}\n", entry.id));
        md.push_str(&format!("date: {}\n", entry.date.to_iso8601()));
        if let Some(upd) = entry.updated_at {
            md.push_str(&format!("updated_at: {}\n", upd.to_iso8601()));
        }
        if !entry.title.trim().is_empty() {
            md.push_str(&format!(
                "title: \"{}\"\n",
                entry.title.trim().replace('"', "\\\"")
            ));
        }
        if entry.is_pinned {
            md.push_str("pinned: true\n");
        }
        if !entry.notebook.trim().is_empty() {
            md.push_str(&format!(
                "notebook: \"{}\"\n",
                normalize_notebook(&entry.notebook).replace('"', "\\\"")
            ));
        }
        if !entry.tags.is_empty() {
            md.push_str(&format!("tags: [{}]\n", tags_to_storage(&entry.tags)));
        }
        md.push_str("---\n\n");
        if !entry.title.trim().is_empty() {
            md.push_str(&format!("# {}\n\n", entry.title.trim()));
        }
        md.push_str(entry.content.trim());
        md.push('\n');

        fs::write(dest_dir.join(filename), md)
            .map_err(|e| format!("Failed to write Markdown file: {e}"))?;
    }

    Ok(entries.len())
}

fn parse_single_markdown_note(
    filename: &str,
    input: &str,
    mtime_fallback: Option<Date>,
) -> Option<Entry> {
    let trimmed = input.trim_start_matches('\u{feff}');
    let mut id: Option<Uuid> = None;
    let mut title = String::new();
    let mut date: Option<Date> = None;
    let mut updated_at: Option<Date> = None;
    let mut is_pinned = false;
    let mut notebook = String::new();
    let mut explicit_tags: Vec<String> = Vec::new();
    let mut body = trimmed;

    if let Some(rest) = trimmed
        .strip_prefix("---\n")
        .or_else(|| trimmed.strip_prefix("---\r\n"))
    {
        let mut fm_end = None;
        let mut offset = 0usize;
        for line in rest.split_inclusive('\n') {
            if line.trim() == "---" {
                fm_end = Some((offset, offset + line.len()));
                break;
            }
            offset += line.len();
        }
        if let Some((end, body_start)) = fm_end {
            let fm = &rest[..end];
            body = &rest[body_start..];
            for line in fm.lines() {
                if let Some((k, v)) = line.split_once(':') {
                    let key = k.trim().to_ascii_lowercase();
                    let val = v.trim().trim_matches('"').trim_matches('\'');
                    match key.as_str() {
                        "id" | "uuid" => id = Uuid::parse_str(val).ok(),
                        "title" => title = val.to_string(),
                        "date" | "created" | "created_at" => date = Date::parse_flexible(val),
                        "updated" | "updated_at" | "modified" => {
                            updated_at = Date::parse_flexible(val)
                        }
                        "pinned" | "starred" => is_pinned = val.eq_ignore_ascii_case("true"),
                        "notebook" | "journal" => notebook = normalize_notebook(val),
                        "tags" => {
                            let stripped = val.trim_start_matches('[').trim_end_matches(']');
                            explicit_tags.extend(tags_from_storage(stripped));
                        }
                        _ => {}
                    }
                }
            }
        }
    }

    let (heading, remaining_body) = split_leading_markdown_heading(body.trim());
    if title.is_empty() && !heading.is_empty() {
        title = heading.clone();
    }
    let content = if !heading.is_empty() && title == heading {
        remaining_body
    } else {
        body.trim().to_string()
    };

    if title.is_empty() && content.is_empty() {
        return None;
    }

    let resolved_date = date
        .or_else(|| infer_date_from_filename(filename))
        .or(mtime_fallback)
        .unwrap_or_else(Date::now);

    let tags = merge_tags(&explicit_tags, &title, &content);
    Some(Entry {
        id: id.unwrap_or_else(Uuid::now_v7),
        title,
        date: resolved_date,
        updated_at,
        content,
        is_pinned,
        tags,
        notebook,
    })
}

fn infer_date_from_filename(filename: &str) -> Option<Date> {
    let base = Path::new(filename)
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or(filename);
    // Match leading YYYY-MM-DD (Obsidian / Logseq daily notes)
    if base.len() >= 10 {
        let prefix = &base[..10];
        if let Some(d) = Date::from_inputs(prefix, "12:00:00", None, 0) {
            return Some(d);
        }
    }
    None
}

fn split_leading_markdown_heading(text: &str) -> (String, String) {
    let mut lines = text.lines();
    if let Some(first) = lines.next() {
        if let Some(h) = first.trim().strip_prefix("# ") {
            let rest = lines.collect::<Vec<_>>().join("\n").trim().to_string();
            return (h.trim().to_string(), rest);
        }
    }
    (String::new(), text.trim().to_string())
}

fn parse_json_timestamp(val: &serde_json::Value) -> Option<Date> {
    match val {
        serde_json::Value::String(s) => Date::parse_flexible(s),
        serde_json::Value::Number(n) => n.as_i64().and_then(date_from_epoch_ms),
        _ => None,
    }
}

fn date_from_epoch_ms(raw: i64) -> Option<Date> {
    // Handle both milliseconds (13 digits) and seconds (10 digits)
    let dt_utc = if raw.abs() > 10_000_000_000 {
        DateTime::from_timestamp_millis(raw)?
    } else {
        DateTime::from_timestamp(raw, 0)?
    };
    let offset = *Local::now().offset();
    Some(Date(offset.from_utc_datetime(&dt_utc.naive_utc())))
}

fn strip_basic_html(raw: &str) -> String {
    if !raw.contains('<') {
        return raw.trim().to_string();
    }
    let normalized = raw
        .replace("<br/>", "\n")
        .replace("<br />", "\n")
        .replace("<br>", "\n")
        .replace("</p>", "\n\n")
        .replace("</div>", "\n")
        .replace("<li>", "- ")
        .replace("</li>", "\n")
        .replace("<strong>", "**")
        .replace("</strong>", "**")
        .replace("<b>", "**")
        .replace("</b>", "**")
        .replace("<em>", "*")
        .replace("</em>", "*")
        .replace("<i>", "*")
        .replace("</i>", "*");

    let mut out = String::with_capacity(normalized.len());
    let mut in_tag = false;
    for ch in normalized.chars() {
        match ch {
            '<' => in_tag = true,
            '>' => in_tag = false,
            _ if !in_tag => out.push(ch),
            _ => {}
        }
    }
    out.replace("&nbsp;", " ")
        .replace("&amp;", "&")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .trim()
        .to_string()
}

fn slugify(title: &str) -> String {
    let mut out = String::new();
    let mut last_dash = false;
    for ch in title.trim().chars().take(36) {
        if ch.is_alphanumeric() {
            for lc in ch.to_lowercase() {
                out.push(lc);
            }
            last_dash = false;
        } else if !last_dash && !out.is_empty() {
            out.push('-');
            last_dash = true;
        }
    }
    out.trim_matches('-').to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_import_day_one_diarium_journey_and_md_folder_roundtrip() {
        // 1. Day One JSON
        let day_one = r##"{
            "entries": [{
                "uuid": "0193a8b4-7c21-7e10-8a42-9f31d52e81b0",
                "creationDate": "2026-05-10T09:15:00Z",
                "text": "# Morning Walk\nCrisp air in the park.",
                "starred": true,
                "tags": ["Outdoors", "Morning"]
            }]
        }"##;
        let d1 = import_auto_from_bytes("DayOne.json", day_one.as_bytes()).unwrap();
        assert_eq!(d1.len(), 1);
        assert_eq!(d1[0].title, "Morning Walk");
        assert!(d1[0].is_pinned);
        assert!(d1[0].tags.contains(&"outdoors".to_string()));

        // 2. Diarium JSON with HTML
        let diarium = r#"[{
            "date": "2026-06-01T21:00:00+02:00",
            "heading": "Rainy Evening",
            "html": "<p>Read a <b>great</b> book.</p>",
            "tags": ["Books"],
            "starred": false
        }]"#;
        let diar = import_auto_from_bytes("diarium.json", diarium.as_bytes()).unwrap();
        assert_eq!(diar.len(), 1);
        assert_eq!(diar[0].title, "Rainy Evening");
        assert_eq!(diar[0].content, "Read a **great** book.");

        // 3. Journey single JSON entry
        let journey = r#"{
            "date_journal": 1764960000000,
            "text": "<p>Hello from Journey</p>",
            "tags": ["travel"]
        }"#;
        let jr = import_auto_from_bytes("entry.json", journey.as_bytes()).unwrap();
        assert_eq!(jr.len(), 1);
        assert_eq!(jr[0].content, "Hello from Journey");
        assert!(jr[0].tags.contains(&"travel".to_string()));

        // 4. Markdown folder export + import roundtrip
        let tmp_dir = std::env::temp_dir().join(format!("journal_md_dir_{}", Uuid::now_v7()));
        export_markdown_folder(&d1, &tmp_dir).unwrap();
        let reimported = import_markdown_folder(&tmp_dir).unwrap();
        assert_eq!(reimported.len(), 1);
        assert_eq!(reimported[0].id, d1[0].id);
        assert_eq!(reimported[0].title, "Morning Walk");
        assert!(reimported[0].is_pinned);
        let _ = fs::remove_dir_all(&tmp_dir);
    }
}
