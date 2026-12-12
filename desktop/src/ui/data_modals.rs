//! Unified Export Modal and symmetric Import Preview Modal for Journal Desktop v4.
//!
//! Unifies notebook/tag/selection/all-entries export, explicit format selection (with automatic
//! extension appending), single-file vs separate-files output, and dry-run import preview.

use iced::widget::{
    Space, button, column, container, row, rule, scrollable, text, text_input,
};
use iced::{Alignment, Element, Length, Padding};

use journal_core::i18n::{I18n, Language};
use journal_core::importers::ExportFileFormat;
use journal_core::storage::ImportPreview;

use crate::ui::design::fonts::{FONT_LORA_REGULAR, FONT_LORA_SEMIBOLD};
use crate::ui::design::icons;
use crate::ui::design::reticle::reticle;
use crate::ui::design::theme::ThemePalette;
use crate::ui::modals::backdrop_box;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ExportScope {
    All,
    Selected,
    Notebook(String),
    Tag(String),
}

pub struct ExportModalProps<'a> {
    pub pal: &'a ThemePalette,
    pub lang: Language,
    pub total_count: usize,
    pub selected_count: usize,
    pub notebooks: &'a [(String, usize)],
    pub tags: &'a [(String, usize)],
    pub active_scope: &'a ExportScope,
    pub active_format: ExportFileFormat,
    pub separate_files: bool,
    pub resolved_count: usize,
}

pub struct ExportModalActions<Message> {
    pub on_close: Message,
    pub on_noop: Message,
    pub on_select_scope: fn(ExportScope) -> Message,
    pub on_select_format: fn(ExportFileFormat) -> Message,
    pub on_select_separate: fn(bool) -> Message,
    pub on_submit: Message,
}

pub fn export_modal<'a, Message: Clone + 'a>(
    props: ExportModalProps<'a>,
    actions: ExportModalActions<Message>,
) -> Element<'a, Message> {
    let pal = props.pal;
    let lang = props.lang;
    let pal_close = pal.clone();

    let header = row![
        icons::icon(icons::EXPORT, 18.0, pal.accent_solid),
        text(I18n::LblExportTitle.tr(lang))
            .size(18)
            .font(FONT_LORA_SEMIBOLD)
            .color(pal.txt_primary),
        Space::new().width(Length::Fill),
        button(icons::icon(icons::CLOSE, 14.0, pal.txt_secondary))
            .padding([6, 8])
            .style(move |_t, s| pal_close.ghost_btn_style(s))
            .on_press(actions.on_close.clone()),
    ]
    .spacing(10)
    .align_y(Alignment::Center);

    // 1. Source chips (All / Selected / Notebooks / #Tags)
    let mut scope_row = row![].spacing(6).align_y(Alignment::Center);
    let push_pill = |r: iced::widget::Row<'a, Message>,
                     label: String,
                     active: bool,
                     msg: Message|
     -> iced::widget::Row<'a, Message> {
        let p = pal.clone();
        r.push(
            button(text(label).size(12).font(FONT_LORA_REGULAR))
                .padding([5, 11])
                .style(move |_t, s| {
                    if active {
                        p.active_pill_btn_style(s)
                    } else {
                        p.secondary_btn_style(s)
                    }
                })
                .on_press(msg),
        )
    };

    scope_row = push_pill(
        scope_row,
        format!("{} ({})", I18n::BtnShowAll.tr(lang), props.total_count),
        *props.active_scope == ExportScope::All,
        (actions.on_select_scope)(ExportScope::All),
    );
    if props.selected_count > 0 {
        scope_row = push_pill(
            scope_row,
            format!("{} ({})", I18n::LblSelectedCount.tr(lang), props.selected_count),
            *props.active_scope == ExportScope::Selected,
            (actions.on_select_scope)(ExportScope::Selected),
        );
    }
    scope_row = push_pill(
        scope_row,
        I18n::OptDefaultNotebook.tr(lang).to_string(),
        *props.active_scope == ExportScope::Notebook(String::new()),
        (actions.on_select_scope)(ExportScope::Notebook(String::new())),
    );
    for (nb, count) in props.notebooks {
        scope_row = push_pill(
            scope_row,
            format!("{nb} ({count})"),
            *props.active_scope == ExportScope::Notebook(nb.clone()),
            (actions.on_select_scope)(ExportScope::Notebook(nb.clone())),
        );
    }
    for (tag, count) in props.tags.iter().take(12) {
        scope_row = push_pill(
            scope_row,
            format!("#{tag} ({count})"),
            *props.active_scope == ExportScope::Tag(tag.clone()),
            (actions.on_select_scope)(ExportScope::Tag(tag.clone())),
        );
    }

    let scope_scroll = scrollable(scope_row)
        .direction(scrollable::Direction::Horizontal(
            scrollable::Scrollbar::new().width(4).scroller_width(4),
        ))
        .width(Length::Fill);

    // 2. Explicit format selector
    let mut format_row = row![].spacing(8).align_y(Alignment::Center);
    for (fmt, label) in [
        (ExportFileFormat::Pdf, "PDF (Lora)"),
        (ExportFileFormat::Markdown, "Markdown (.md)"),
        (ExportFileFormat::Json, "JSON (.json)"),
    ] {
        format_row = push_pill(
            format_row,
            label.to_string(),
            props.active_format == fmt,
            (actions.on_select_format)(fmt),
        );
    }

    // 3. Single file vs Separate files (folder)
    let mut mode_row = row![].spacing(8).align_y(Alignment::Center);
    mode_row = push_pill(
        mode_row,
        I18n::OptSingleFile.tr(lang).to_string(),
        !props.separate_files,
        (actions.on_select_separate)(false),
    );
    mode_row = push_pill(
        mode_row,
        I18n::OptSeparateFiles.tr(lang).to_string(),
        props.separate_files,
        (actions.on_select_separate)(true),
    );

    let pal_cancel = pal.clone();
    let pal_go = pal.clone();
    let mut submit_btn = button(
        row![
            icons::icon(icons::EXPORT, 14.0, pal.txt_inverse),
            text(format!(
                "{} ({})",
                I18n::BtnDoExport.tr(lang),
                props.resolved_count
            ))
            .size(13)
            .font(FONT_LORA_SEMIBOLD),
        ]
        .spacing(7)
        .align_y(Alignment::Center),
    )
    .padding([8, 16])
    .style(move |_t, s| pal_go.primary_btn_style(s));
    if props.resolved_count > 0 {
        submit_btn = submit_btn.on_press(actions.on_submit);
    }

    let footer = row![
        Space::new().width(Length::Fill),
        button(
            text(I18n::BtnCancel.tr(lang))
                .size(13)
                .font(FONT_LORA_REGULAR)
        )
        .padding([8, 14])
        .style(move |_t, s| pal_cancel.secondary_btn_style(s))
        .on_press(actions.on_close.clone()),
        reticle(submit_btn, pal.accent_solid),
    ]
    .spacing(8)
    .align_y(Alignment::Center);

    let pal_modal = pal.clone();
    let card = container(
        column![
            header,
            rule::horizontal(1).style({
                let p = pal.clone();
                move |_| p.rule_style()
            }),
            text(I18n::LblExportSource.tr(lang))
                .size(12)
                .font(FONT_LORA_SEMIBOLD)
                .color(pal.txt_secondary),
            scope_scroll,
            text(I18n::LblExportFormat.tr(lang))
                .size(12)
                .font(FONT_LORA_SEMIBOLD)
                .color(pal.txt_secondary),
            format_row,
            text(I18n::LblExportMode.tr(lang))
                .size(12)
                .font(FONT_LORA_SEMIBOLD)
                .color(pal.txt_secondary),
            mode_row,
            rule::horizontal(1).style({
                let p = pal.clone();
                move |_| p.rule_style()
            }),
            footer,
        ]
        .spacing(11),
    )
    .width(Length::Fixed(520.0))
    .padding(18)
    .style(move |_| pal_modal.island_alt_style());

    backdrop_box(
        true,
        pal.is_dark,
        Padding::ZERO,
        true,
        card.into(),
        actions.on_close,
        actions.on_noop,
    )
}

pub struct ImportModalProps<'a> {
    pub pal: &'a ThemePalette,
    pub lang: Language,
    pub source_label: Option<&'a str>,
    pub preview: Option<&'a ImportPreview>,
    pub target_notebook: &'a str,
    pub extra_tag: &'a str,
    pub existing_notebooks: &'a [(String, usize)],
}

pub struct ImportModalActions<Message> {
    pub on_close: Message,
    pub on_noop: Message,
    pub on_pick_files: Message,
    pub on_pick_folder: Message,
    pub on_target_notebook_change: fn(String) -> Message,
    pub on_extra_tag_change: fn(String) -> Message,
    pub on_confirm: Message,
}

pub fn import_modal<'a, Message: Clone + 'a>(
    props: ImportModalProps<'a>,
    actions: ImportModalActions<Message>,
) -> Element<'a, Message> {
    let pal = props.pal;
    let lang = props.lang;
    let pal_close = pal.clone();
    let pal_files = pal.clone();
    let pal_folder = pal.clone();

    let header = row![
        icons::icon(icons::IMPORT, 18.0, pal.accent_solid),
        text(I18n::LblImportTitle.tr(lang))
            .size(18)
            .font(FONT_LORA_SEMIBOLD)
            .color(pal.txt_primary),
        Space::new().width(Length::Fill),
        button(icons::icon(icons::CLOSE, 14.0, pal.txt_secondary))
            .padding([6, 8])
            .style(move |_t, s| pal_close.ghost_btn_style(s))
            .on_press(actions.on_close.clone()),
    ]
    .spacing(10)
    .align_y(Alignment::Center);

    let pick_row = row![
        reticle(
            button(
                row![
                    icons::icon(icons::IMPORT, 14.0, pal.txt_primary),
                    text(I18n::BtnPickFiles.tr(lang))
                        .size(13)
                        .font(FONT_LORA_SEMIBOLD),
                ]
                .spacing(7)
                .align_y(Alignment::Center),
            )
            .padding([8, 14])
            .style(move |_t, s| pal_files.secondary_btn_style(s))
            .on_press(actions.on_pick_files),
            pal.accent_solid,
        ),
        reticle(
            button(
                row![
                    icons::icon(icons::IMPORT, 14.0, pal.txt_primary),
                    text(I18n::BtnPickFolder.tr(lang))
                        .size(13)
                        .font(FONT_LORA_REGULAR),
                ]
                .spacing(7)
                .align_y(Alignment::Center),
            )
            .padding([8, 14])
            .style(move |_t, s| pal_folder.secondary_btn_style(s))
            .on_press(actions.on_pick_folder),
            pal.accent_solid,
        ),
    ]
    .spacing(8)
    .align_y(Alignment::Center);

    let pal_prev = pal.clone();
    let preview_box = if let Some(prev) = props.preview {
        let src = props.source_label.unwrap_or("backup");
        container(
            column![
                text(src)
                    .size(13)
                    .font(FONT_LORA_SEMIBOLD)
                    .color(pal.txt_primary),
                text(format!(
                    "+{}  •  {} ({} total)",
                    prev.new_count, prev.duplicate_count, prev.total
                ))
                .size(12)
                .font(FONT_LORA_REGULAR)
                .color(pal.accent_solid),
            ]
            .spacing(3),
        )
        .width(Length::Fill)
        .padding([10, 12])
        .style(move |_| pal_prev.card_style(true))
    } else {
        container(
            text(I18n::LblImportPreview.tr(lang))
                .size(12)
                .font(FONT_LORA_REGULAR)
                .color(pal.txt_secondary),
        )
        .width(Length::Fill)
        .padding([10, 12])
        .style(move |_| pal_prev.card_style(false))
    };

    let pal_nb = pal.clone();
    let pal_tag = pal.clone();
    let nb_input = text_input(
        I18n::PlaceholderOptionalNotebook.tr(lang),
        props.target_notebook,
    )
    .on_input(actions.on_target_notebook_change)
    .font(FONT_LORA_REGULAR)
    .size(13)
    .padding([7, 10])
    .width(Length::Fill)
    .style(move |_t, s| pal_nb.input_style(s));

    let tag_input = text_input(I18n::PlaceholderOptionalTag.tr(lang), props.extra_tag)
        .on_input(actions.on_extra_tag_change)
        .font(FONT_LORA_REGULAR)
        .size(13)
        .padding([7, 10])
        .width(Length::Fill)
        .style(move |_t, s| pal_tag.input_style(s));

    let mut body = column![
        pick_row,
        preview_box,
        text(I18n::LblTargetNotebook.tr(lang))
            .size(12)
            .font(FONT_LORA_SEMIBOLD)
            .color(pal.txt_secondary),
        nb_input,
    ]
    .spacing(8);

    if !props.existing_notebooks.is_empty() {
        let mut nb_chips = row![].spacing(6).align_y(Alignment::Center);
        for (nb, _) in props.existing_notebooks {
            let p = pal.clone();
            let active = props.target_notebook.trim() == nb.as_str();
            let owned = nb.clone();
            nb_chips = nb_chips.push(
                button(text(nb.as_str()).size(11).font(FONT_LORA_REGULAR))
                    .padding([3, 9])
                    .style(move |_t, s| {
                        if active {
                            p.active_pill_btn_style(s)
                        } else {
                            p.secondary_btn_style(s)
                        }
                    })
                    .on_press((actions.on_target_notebook_change)(owned)),
            );
        }
        body = body.push(
            scrollable(nb_chips)
                .direction(scrollable::Direction::Horizontal(
                    scrollable::Scrollbar::new().width(3).scroller_width(3),
                ))
                .width(Length::Fill),
        );
    }

    body = body
        .push(
            text(I18n::LblExtraTag.tr(lang))
                .size(12)
                .font(FONT_LORA_SEMIBOLD)
                .color(pal.txt_secondary),
        )
        .push(tag_input);

    let new_count = props.preview.map(|p| p.new_count).unwrap_or(0);
    let pal_cancel = pal.clone();
    let pal_go = pal.clone();
    let mut confirm_btn = button(
        row![
            icons::icon(icons::IMPORT, 14.0, pal.txt_inverse),
            text(format!("{} ({new_count})", I18n::BtnDoImport.tr(lang)))
                .size(13)
                .font(FONT_LORA_SEMIBOLD),
        ]
        .spacing(7)
        .align_y(Alignment::Center),
    )
    .padding([8, 16])
    .style(move |_t, s| pal_go.primary_btn_style(s));
    if new_count > 0 {
        confirm_btn = confirm_btn.on_press(actions.on_confirm);
    }

    let footer = row![
        Space::new().width(Length::Fill),
        button(
            text(I18n::BtnCancel.tr(lang))
                .size(13)
                .font(FONT_LORA_REGULAR)
        )
        .padding([8, 14])
        .style(move |_t, s| pal_cancel.secondary_btn_style(s))
        .on_press(actions.on_close.clone()),
        reticle(confirm_btn, pal.accent_solid),
    ]
    .spacing(8)
    .align_y(Alignment::Center);

    let pal_modal = pal.clone();
    let card = container(
        column![
            header,
            rule::horizontal(1).style({
                let p = pal.clone();
                move |_| p.rule_style()
            }),
            body,
            rule::horizontal(1).style({
                let p = pal.clone();
                move |_| p.rule_style()
            }),
            footer,
        ]
        .spacing(11),
    )
    .width(Length::Fixed(500.0))
    .padding(18)
    .style(move |_| pal_modal.island_alt_style());

    backdrop_box(
        true,
        pal.is_dark,
        Padding::ZERO,
        true,
        card.into(),
        actions.on_close,
        actions.on_noop,
    )
}
