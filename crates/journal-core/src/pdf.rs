use genpdf::elements::{Break, PageBreak, Paragraph};
use genpdf::fonts::{FontData, FontFamily};
use genpdf::{Alignment, Document, Element, Margins, SimplePageDecorator, style};

use crate::entry::Entry;
use crate::i18n::{I18n, Language};

/// Generates an archival book-style PDF document using the embedded Lora TrueType font family
/// (full Unicode support for Ukrainian Cyrillic, Polish diacritics, and Latin).
pub fn export_entries_to_pdf(
    entries: &[Entry],
    doc_title: &str,
    lang: Language,
    font_regular: &[u8],
    font_bold: &[u8],
    font_italic: &[u8],
    font_bold_italic: &[u8],
) -> Result<Vec<u8>, String> {
    let regular =
        FontData::new(font_regular.to_vec(), None).map_err(|e| format!("Lora Regular error: {e}"))?;
    let bold =
        FontData::new(font_bold.to_vec(), None).map_err(|e| format!("Lora Bold error: {e}"))?;
    let italic =
        FontData::new(font_italic.to_vec(), None).map_err(|e| format!("Lora Italic error: {e}"))?;
    let bold_italic = FontData::new(font_bold_italic.to_vec(), None)
        .map_err(|e| format!("Lora BoldItalic error: {e}"))?;

    let font_family = FontFamily {
        regular,
        bold,
        italic,
        bold_italic,
    };

    let mut doc = Document::new(font_family);
    let title = if doc_title.trim().is_empty() {
        I18n::AppTitle.tr(lang)
    } else {
        doc_title.trim()
    };
    doc.set_title(title);
    doc.set_minimal_conformance();
    doc.set_line_spacing(1.45);
    doc.set_font_size(11);

    let mut decorator = SimplePageDecorator::new();
    decorator.set_margins(Margins::trbl(22, 24, 22, 24));
    let header_title = title.to_string();
    decorator.set_header(move |page| {
        Paragraph::new(format!("{header_title}   —   {page}"))
            .aligned(Alignment::Right)
            .styled(style::Style::new().with_font_size(8))
    });
    doc.set_page_decorator(decorator);

    // Cover / header block
    doc.push(
        Paragraph::new(title)
            .aligned(Alignment::Center)
            .styled(style::Style::new().bold().with_font_size(22)),
    );
    doc.push(Break::new(0.4));
    doc.push(
        Paragraph::new(format!("{} • {}", entries.len(), I18n::SidebarTitle.tr(lang)))
            .aligned(Alignment::Center)
            .styled(style::Style::new().italic().with_font_size(10)),
    );
    doc.push(Break::new(1.5));

    for (idx, entry) in entries.iter().enumerate() {
        if idx > 0 {
            doc.push(Break::new(1.2));
        }

        let heading = if entry.title.trim().is_empty() {
            entry.date.format_human(lang)
        } else {
            entry.title.trim().to_string()
        };

        doc.push(
            Paragraph::new(heading).styled(style::Style::new().bold().with_font_size(15)),
        );

        let mut meta = entry.date.format_human(lang);
        if !entry.notebook.trim().is_empty() {
            meta.push_str("   •   ");
            meta.push_str(entry.notebook.trim());
        }
        if !entry.tags.is_empty() {
            let tag_line = entry
                .tags
                .iter()
                .map(|t| format!("#{t}"))
                .collect::<Vec<_>>()
                .join(" ");
            meta.push_str("   •   ");
            meta.push_str(&tag_line);
        }
        doc.push(Paragraph::new(meta).styled(style::Style::new().italic().with_font_size(9)));
        doc.push(Break::new(0.5));

        for line in entry.content.lines() {
            let t = line.trim();
            if t.is_empty() {
                doc.push(Break::new(0.45));
            } else if let Some(h) = t.strip_prefix("### ") {
                doc.push(Paragraph::new(h).styled(style::Style::new().bold().with_font_size(12)));
            } else if let Some(h) = t.strip_prefix("## ") {
                doc.push(Paragraph::new(h).styled(style::Style::new().bold().with_font_size(13)));
            } else if let Some(h) = t.strip_prefix("# ") {
                doc.push(Paragraph::new(h).styled(style::Style::new().bold().with_font_size(14)));
            } else if let Some(q) = t.strip_prefix("> ") {
                doc.push(
                    Paragraph::new(format!("“{q}”"))
                        .styled(style::Style::new().italic().with_font_size(11)),
                );
            } else if let Some(item) = t.strip_prefix("- ").or_else(|| t.strip_prefix("* ")) {
                doc.push(Paragraph::new(format!("• {item}")));
            } else {
                doc.push(Paragraph::new(line));
            }
        }

        if idx + 1 < entries.len() && entry.content.len() > 1400 {
            doc.push(PageBreak::new());
        }
    }

    let mut buf = Vec::new();
    doc.render(&mut buf)
        .map_err(|e| format!("PDF rendering failed: {e}"))?;
    Ok(buf)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::entry::Date;
    use uuid::Uuid;

    #[test]
    fn test_pdf_export_embeds_lora_unicode() {
        let regular = include_bytes!("../../../desktop/src/data/fonts/Lora-Regular.ttf");
        let bold = include_bytes!("../../../desktop/src/data/fonts/Lora-Bold.ttf");
        let italic = include_bytes!("../../../desktop/src/data/fonts/Lora-Italic.ttf");
        let bold_italic = include_bytes!("../../../desktop/src/data/fonts/Lora-BoldItalic.ttf");

        let entries = vec![Entry {
            id: Uuid::now_v7(),
            title: "Вечірні думки та książki".to_string(),
            date: Date::parse_iso8601("2026-12-06T20:15:00+01:00").unwrap(),
            updated_at: None,
            content: "## Підсумок\nСьогодні гарний день.\n- Прогулянка\n> Спокій".to_string(),
            is_pinned: true,
            tags: vec!["спокій".to_string()],
            notebook: "Особисте".to_string(),
        }];

        let bytes = export_entries_to_pdf(
            &entries,
            "Щоденник",
            Language::Uk,
            regular,
            bold,
            italic,
            bold_italic,
        )
        .unwrap();
        assert!(bytes.starts_with(b"%PDF-"));
        assert!(bytes.len() > 2000);
    }
}
