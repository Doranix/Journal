//! Pure, Unicode-safe Markdown selection-wrapping and clipboard formatting helpers.
//!
//! Shared between Desktop (`iced::widget::text_editor`) and Android (Compose `TextFieldValue`
//! via UniFFI) so formatting toolbar buttons behave identically on every platform:
//! selected text is wrapped/unwrapped (toggled) instead of overwritten.

use crate::entry::Entry;
use crate::i18n::Language;

/// Supported Markdown formatting actions exposed in both Desktop and Android toolbars.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MdFormat {
    H1,
    H2,
    Bold,
    Italic,
    Quote,
    Code,
    Bullet,
    Checkbox,
    Rule,
}

/// Result of applying a Markdown formatting action to text with a selection range.
/// Indices are expressed in the unit requested by the caller (`char` or UTF-16 code units).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MarkdownWrapResult {
    pub text: String,
    pub sel_start: usize,
    pub sel_end: usize,
}

/// Applies or toggles `fmt` around `[sel_start, sel_end)` using UTF-16 code-unit offsets
/// (the native coordinate space of Android/Kotlin `TextFieldValue.selection`).
pub fn apply_markdown_wrap_utf16(
    text: &str,
    sel_start_u16: usize,
    sel_end_u16: usize,
    fmt: MdFormat,
) -> MarkdownWrapResult {
    let (a_u16, b_u16) = if sel_start_u16 <= sel_end_u16 {
        (sel_start_u16, sel_end_u16)
    } else {
        (sel_end_u16, sel_start_u16)
    };
    let start_byte = utf16_to_byte_offset(text, a_u16);
    let end_byte = utf16_to_byte_offset(text, b_u16);
    let (new_text, new_start_byte, new_end_byte) =
        apply_markdown_wrap_bytes(text, start_byte, end_byte, fmt);
    MarkdownWrapResult {
        sel_start: byte_to_utf16_offset(&new_text, new_start_byte),
        sel_end: byte_to_utf16_offset(&new_text, new_end_byte),
        text: new_text,
    }
}

/// Applies or toggles `fmt` around `[sel_start, sel_end)` using Unicode scalar (`char`) offsets.
pub fn apply_markdown_wrap_chars(
    text: &str,
    sel_start_char: usize,
    sel_end_char: usize,
    fmt: MdFormat,
) -> MarkdownWrapResult {
    let (a, b) = if sel_start_char <= sel_end_char {
        (sel_start_char, sel_end_char)
    } else {
        (sel_end_char, sel_start_char)
    };
    let start_byte = char_to_byte_offset(text, a);
    let end_byte = char_to_byte_offset(text, b);
    let (new_text, new_start_byte, new_end_byte) =
        apply_markdown_wrap_bytes(text, start_byte, end_byte, fmt);
    MarkdownWrapResult {
        sel_start: new_text[..new_start_byte].chars().count(),
        sel_end: new_text[..new_end_byte].chars().count(),
        text: new_text,
    }
}

/// Core UTF-8 byte-boundary formatter. Always preserves valid UTF-8 and never drops selected text.
pub fn apply_markdown_wrap_bytes(
    text: &str,
    sel_start: usize,
    sel_end: usize,
    fmt: MdFormat,
) -> (String, usize, usize) {
    let len = text.len();
    let start = clamp_to_char_boundary(text, sel_start.min(len));
    let end = clamp_to_char_boundary(text, sel_end.min(len));
    let (start, end) = if start <= end { (start, end) } else { (end, start) };

    match fmt {
        MdFormat::Bold => wrap_inline(text, start, end, "**"),
        MdFormat::Italic => wrap_inline(text, start, end, "*"),
        MdFormat::Code => {
            let selected = &text[start..end];
            if selected.contains('\n') {
                wrap_inline(text, start, end, "\n```\n")
            } else {
                wrap_inline(text, start, end, "`")
            }
        }
        MdFormat::H1 => toggle_line_prefix(text, start, end, "# "),
        MdFormat::H2 => toggle_line_prefix(text, start, end, "## "),
        MdFormat::Quote => toggle_line_prefix(text, start, end, "> "),
        MdFormat::Bullet => toggle_line_prefix(text, start, end, "- "),
        MdFormat::Checkbox => toggle_line_prefix(text, start, end, "- [ ] "),
        MdFormat::Rule => {
            let mut out = String::with_capacity(text.len() + 6);
            out.push_str(&text[..end]);
            let insert = if end == 0 || text[..end].ends_with('\n') {
                "---\n"
            } else {
                "\n---\n"
            };
            out.push_str(insert);
            let cursor = out.len();
            out.push_str(&text[end..]);
            (out, cursor, cursor)
        }
    }
}

/// Wraps `[start, end)` in symmetric inline markers (`**`, `*`, `` ` ``), or unwraps if already
/// wrapped (both when markers are inside the selection or immediately flanking it).
fn wrap_inline(text: &str, start: usize, end: usize, marker: &str) -> (String, usize, usize) {
    let m = marker.len();
    let before = &text[..start];
    let selected = &text[start..end];
    let after = &text[end..];

    // Case 1: Empty selection -> insert empty pair and place cursor inside so user types directly.
    if start == end {
        let mut out = String::with_capacity(text.len() + m * 2);
        out.push_str(before);
        out.push_str(marker);
        let cursor = out.len();
        out.push_str(marker);
        out.push_str(after);
        return (out, cursor, cursor);
    }

    // Case 2: Markers immediately flank the selected text -> unwrap (toggle off).
    if before.ends_with(marker) && after.starts_with(marker) {
        // Guard against misreading `**bold**` as `*` italic when toggling `*` around bold text.
        let italic_inside_bold = marker == "*"
            && before.ends_with("**")
            && !before.ends_with("***")
            && after.starts_with("**")
            && !after.starts_with("***");
        if !italic_inside_bold {
            let new_start = start - m;
            let mut out = String::with_capacity(text.len() - m * 2);
            out.push_str(&before[..new_start]);
            out.push_str(selected);
            let new_end = out.len();
            out.push_str(&after[m..]);
            return (out, new_start, new_end);
        }
    }

    // Case 3: User selected including the markers themselves (e.g. selected `**word**`) -> unwrap.
    if selected.len() >= m * 2 && selected.starts_with(marker) && selected.ends_with(marker) {
        let inner = &selected[m..selected.len() - m];
        let mut out = String::with_capacity(text.len() - m * 2);
        out.push_str(before);
        out.push_str(inner);
        let new_end = out.len();
        out.push_str(after);
        return (out, start, new_end);
    }

    // Case 4: Wrap selected text and keep the inner text selected for easy repeat toggle.
    let mut out = String::with_capacity(text.len() + m * 2);
    out.push_str(before);
    out.push_str(marker);
    let new_start = out.len();
    out.push_str(selected);
    let new_end = out.len();
    out.push_str(marker);
    out.push_str(after);
    (out, new_start, new_end)
}

/// Toggles a line-start Markdown prefix (`# `, `## `, `> `, `- `, `- [ ] `) across every line
/// touched by `[start, end)`.
fn toggle_line_prefix(
    text: &str,
    start: usize,
    end: usize,
    prefix: &str,
) -> (String, usize, usize) {
    let line_start = text[..start].rfind('\n').map(|i| i + 1).unwrap_or(0);
    let line_end = text[end..]
        .find('\n')
        .map(|i| end + i)
        .unwrap_or(text.len());

    let block = &text[line_start..line_end];
    let lines: Vec<&str> = block.split('\n').collect();
    let all_have_prefix = lines
        .iter()
        .filter(|l| !l.is_empty() || lines.len() == 1)
        .all(|l| l.starts_with(prefix));

    let transformed: Vec<String> = lines
        .iter()
        .map(|line| {
            if all_have_prefix {
                line.strip_prefix(prefix).unwrap_or(line).to_string()
            } else if line.is_empty() && lines.len() > 1 {
                String::new()
            } else {
                format!("{prefix}{line}")
            }
        })
        .collect();

    let joined = transformed.join("\n");
    let mut out = String::with_capacity(text.len() + joined.len());
    out.push_str(&text[..line_start]);
    out.push_str(&joined);
    let new_block_end = out.len();
    out.push_str(&text[line_end..]);

    if start == end {
        let delta = joined.len() as isize - block.len() as isize;
        let cursor = ((start as isize + delta).max(line_start as isize) as usize).min(new_block_end);
        (out, cursor, cursor)
    } else {
        (out, line_start, new_block_end)
    }
}

/// Formats an entry cleanly for 1-click clipboard copy (title, human date, notebook, body).
pub fn format_entry_for_clipboard(entry: &Entry, lang: Language) -> String {
    let mut out = String::new();
    let has_title = !entry.title.trim().is_empty();
    if has_title {
        out.push_str(entry.title.trim());
        out.push('\n');
    }
    out.push_str(&entry.date.format_human(lang));
    if !entry.notebook.trim().is_empty() {
        out.push_str(" · ");
        out.push_str(entry.notebook.trim());
    }
    if !entry.content.trim().is_empty() {
        out.push_str("\n\n");
        out.push_str(entry.content.trim());
    }
    out
}

fn clamp_to_char_boundary(s: &str, mut idx: usize) -> usize {
    idx = idx.min(s.len());
    while idx > 0 && !s.is_char_boundary(idx) {
        idx -= 1;
    }
    idx
}

fn char_to_byte_offset(s: &str, char_idx: usize) -> usize {
    s.char_indices()
        .nth(char_idx)
        .map(|(b, _)| b)
        .unwrap_or(s.len())
}

fn utf16_to_byte_offset(s: &str, u16_target: usize) -> usize {
    let mut acc = 0usize;
    for (byte_idx, ch) in s.char_indices() {
        if acc >= u16_target {
            return byte_idx;
        }
        acc += ch.len_utf16();
    }
    s.len()
}

fn byte_to_utf16_offset(s: &str, byte_target: usize) -> usize {
    let clamped = clamp_to_char_boundary(s, byte_target);
    s[..clamped].encode_utf16().count()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::entry::Date;
    use uuid::Uuid;

    #[test]
    fn test_inline_wrap_and_toggle_unicode_and_emoji() {
        let src = "Привіт 🌟 світ";
        // Select "світ" in UTF-16: "Привіт " (7) + "🌟" (2 UTF-16 units) + " " (1) = 10..14
        let wrapped = apply_markdown_wrap_utf16(src, 10, 14, MdFormat::Bold);
        assert_eq!(wrapped.text, "Привіт 🌟 **світ**");
        assert_eq!(wrapped.sel_start, 12);
        assert_eq!(wrapped.sel_end, 16);

        // Toggle off with same selection -> restores exact original text!
        let unwrapped = apply_markdown_wrap_utf16(
            &wrapped.text,
            wrapped.sel_start,
            wrapped.sel_end,
            MdFormat::Bold,
        );
        assert_eq!(unwrapped.text, src);
        assert_eq!(unwrapped.sel_start, 10);
        assert_eq!(unwrapped.sel_end, 14);
    }

    #[test]
    fn test_empty_selection_places_cursor_inside_markers() {
        let res = apply_markdown_wrap_chars("Думка: ", 7, 7, MdFormat::Italic);
        assert_eq!(res.text, "Думка: **");
        assert_eq!(res.sel_start, 8);
        assert_eq!(res.sel_end, 8);
    }

    #[test]
    fn test_multiline_block_prefix_wrap_and_toggle() {
        let src = "Перший\nДругий";
        let res = apply_markdown_wrap_chars(src, 0, src.chars().count(), MdFormat::Checkbox);
        assert_eq!(res.text, "- [ ] Перший\n- [ ] Другий");

        let off = apply_markdown_wrap_chars(&res.text, res.sel_start, res.sel_end, MdFormat::Checkbox);
        assert_eq!(off.text, src);
    }

    #[test]
    fn test_clipboard_format() {
        let entry = Entry {
            id: Uuid::now_v7(),
            title: "Канеман".to_string(),
            date: Date::parse_iso8601("2026-12-07T13:03:00+01:00").unwrap(),
            updated_at: None,
            content: "Система 1 і Система 2".to_string(),
            is_pinned: false,
            tags: vec![],
            notebook: "Читання".to_string(),
        };
        let clip = format_entry_for_clipboard(&entry, Language::Uk);
        assert!(clip.starts_with("Канеман\n7 грудня 2026, 13:03 · Читання\n\nСистема 1 і Система 2"));
    }
}
