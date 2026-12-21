use std::sync::Arc;
use iced::border::Radius;
use iced::widget::{
    Space, button, column, container, markdown, rich_text, row, rule, scrollable, text,
    text_editor, text_input,
};
use iced::{Alignment, Background, Border, Color, Element, Length, Padding};
use crate::core::entry::Entry;
use crate::core::i18n::{I18n, Language};
pub use journal_core::markdown::MdFormat;
use journal_core::markdown::apply_markdown_wrap_bytes;
use crate::ui::design::fonts::{FONT_LORA_REGULAR, FONT_LORA_SEMIBOLD};
use crate::ui::design::icons;
use crate::ui::design::reticle::reticle;
use crate::ui::design::theme::ThemePalette;

/// Optimal ~68ch editorial measure for 17px Lora (65–75 characters per line).
const READING_COLUMN_MAX_WIDTH: f32 = 640.0;
const EDITING_COLUMN_MAX_WIDTH: f32 = 680.0;
const EDITORIAL_LINE_HEIGHT: f32 = 1.65;

struct EditorialViewer;

impl<'a> markdown::Viewer<'a, markdown::Uri> for EditorialViewer {
    fn on_link_click(url: markdown::Uri) -> markdown::Uri {
        url
    }

    fn paragraph(
        &self,
        settings: markdown::Settings,
        md_text: &markdown::Text,
    ) -> Element<'a, markdown::Uri> {
        rich_text(md_text.spans(settings.style))
            .size(settings.text_size)
            .line_height(text::LineHeight::Relative(EDITORIAL_LINE_HEIGHT))
            .on_link_click(Self::on_link_click)
            .into()
    }
}

/// Wraps or toggles Markdown syntax around the active selection without losing selected text.
/// If nothing is selected, inserts empty symmetric markers and positions the cursor inside.
pub fn apply_md_format(content: &mut text_editor::Content, fmt: MdFormat) {
    if let Some(sel) = content.selection() {
        if !sel.is_empty() {
            let (wrapped, _, _) = apply_markdown_wrap_bytes(&sel, 0, sel.len(), fmt);
            content.perform(text_editor::Action::Edit(text_editor::Edit::Paste(
                Arc::new(wrapped),
            )));
            return;
        }
    }

    // Empty selection: insert clean markers and step cursor back inside inline pairs.
    let (inserted, cursor_byte, _) = apply_markdown_wrap_bytes("", 0, 0, fmt);
    let tail_chars = inserted[cursor_byte..].chars().count();
    content.perform(text_editor::Action::Edit(text_editor::Edit::Paste(
        Arc::new(inserted),
    )));
    for _ in 0..tail_chars {
        content.perform(text_editor::Action::Move(text_editor::Motion::Left));
    }
}

pub fn format_duration(secs: u32) -> String {
    format!("{:02}:{:02}", secs / 60, secs % 60)
}

pub struct EditorStateView<'a> {
    pub entry: Option<&'a Entry>,
    pub is_editing: bool,
    pub is_preview: bool,
    pub is_dirty: bool,
    pub date_picker_open: bool,
    pub draft_title: &'a str,
    pub draft_date: &'a str,
    pub draft_time: &'a str,
    pub draft_notebook: &'a str,
    pub available_notebooks: &'a [(String, usize)],
    pub editor_content: &'a text_editor::Content,
    pub markdown_items: &'a [markdown::Item],
    pub preview_items: &'a [markdown::Item],
    pub lang: Language,
    pub pal: &'a ThemePalette,
    pub recording_dictation: bool,
    pub recording_secs: u32,
    pub dictation_transcribing: bool,
    /// `0.0` = recessed into background, `1.0` = fully popped-out translucent capsule.
    pub format_bar_reveal: f32,
}

pub struct EditorActions<Message> {
    pub on_new_entry: Message,
    pub on_edit: Message,
    pub on_save: Message,
    pub on_cancel_edit: Message,
    pub on_toggle_preview: Message,
    pub on_toggle_pin: Message,
    pub on_copy_entry: Message,
    pub on_delete_entry: Message,
    pub on_toggle_date_picker: Message,
    pub on_toggle_dictation: Message,
    pub on_title_change: fn(String) -> Message,
    pub on_time_change: fn(String) -> Message,
    pub on_notebook_change: fn(String) -> Message,
    pub on_editor_action: fn(text_editor::Action) -> Message,
    pub on_md_format: fn(MdFormat) -> Message,
    pub on_link_click: fn(markdown::Uri) -> Message,
    pub on_select_tag: fn(String) -> Message,
    pub on_select_notebook: fn(String) -> Message,
}

pub fn view_editor<'a, Message: Clone + 'a>(
    state: EditorStateView<'a>,
    actions: EditorActions<Message>,
) -> Element<'a, Message> {
    let pal = state.pal;
    let lang = state.lang;

    let Some(entry) = state.entry else {
        let pal_btn = pal.clone();
        let pal_icon = pal.clone();
        return container(
            column![
                container(icons::icon(icons::JOURNAL_MARK, 34.0, pal.accent_solid))
                    .padding(16)
                    .style(move |_| container::Style {
                        background: Some(Background::Gradient(pal_icon.bg_card)),
                        border: Border {
                            color: pal_icon.border_main,
                            width: 1.0,
                            radius: Radius::new(16.0),
                        },
                        ..container::Style::default()
                    }),
                text(I18n::MsgSelectOrCreate.tr(lang))
                    .size(16)
                    .font(FONT_LORA_REGULAR)
                    .color(pal.txt_secondary),
                reticle(
                    button(
                        row![
                            icons::icon(icons::PLUS, 15.0, pal.txt_inverse),
                            text(I18n::BtnAddEntry.tr(lang))
                                .size(14)
                                .font(FONT_LORA_SEMIBOLD),
                        ]
                        .spacing(8)
                        .align_y(Alignment::Center),
                    )
                    .padding([9, 18])
                    .style(move |_t, s| pal_btn.primary_btn_style(s))
                    .on_press(actions.on_new_entry),
                    pal.accent_solid,
                ),
            ]
            .spacing(16)
            .align_x(Alignment::Center),
        )
        .width(Length::Fill)
        .height(Length::Fill)
        .center_x(Length::Fill)
        .center_y(Length::Fill)
        .into();
    };

    // --- Top Toolbar ---
    let left_controls: Element<'a, Message> = if state.is_editing {
        let pal_save = pal.clone();
        let pal_cancel = pal.clone();
        let pal_prev = pal.clone();
        let is_preview = state.is_preview;

        row![
            reticle(
                button(
                    row![
                        icons::icon(icons::SAVE, 14.0, pal.txt_inverse),
                        text(I18n::BtnSave.tr(lang))
                            .size(13)
                            .font(FONT_LORA_SEMIBOLD),
                    ]
                    .spacing(7)
                    .align_y(Alignment::Center),
                )
                .padding([7, 14])
                .style(move |_t, s| pal_save.primary_btn_style(s))
                .on_press(actions.on_save),
                pal.accent_solid,
            ),
            reticle(
                button(
                    row![
                        icons::icon(icons::CLOSE, 14.0, pal.txt_primary),
                        text(I18n::BtnCancel.tr(lang))
                            .size(13)
                            .font(FONT_LORA_REGULAR),
                    ]
                    .spacing(6)
                    .align_y(Alignment::Center),
                )
                .padding([7, 12])
                .style(move |_t, s| pal_cancel.secondary_btn_style(s))
                .on_press(actions.on_cancel_edit),
                pal.accent_solid,
            ),
            reticle(
                button(
                    row![
                        icons::icon(
                            icons::EYE,
                            14.0,
                            if is_preview {
                                pal.accent_solid
                            } else {
                                pal.txt_primary
                            },
                        ),
                        text(I18n::BtnPreview.tr(lang))
                            .size(13)
                            .font(FONT_LORA_REGULAR),
                    ]
                    .spacing(6)
                    .align_y(Alignment::Center),
                )
                .padding([7, 12])
                .style(move |_t, s| {
                    if is_preview {
                        pal_prev.active_pill_btn_style(s)
                    } else {
                        pal_prev.secondary_btn_style(s)
                    }
                })
                .on_press(actions.on_toggle_preview),
                pal.accent_solid,
            ),
        ]
        .spacing(8)
        .align_y(Alignment::Center)
        .into()
    } else {
        let pal_edit = pal.clone();
        let pal_pin = pal.clone();
        let pal_copy = pal.clone();
        let pal_del = pal.clone();
        let is_pinned = entry.is_pinned;
        row![
            reticle(
                button(
                    row![
                        icons::icon(icons::EDIT, 14.0, pal.txt_primary),
                        text(I18n::BtnEdit.tr(lang))
                            .size(13)
                            .font(FONT_LORA_SEMIBOLD),
                    ]
                    .spacing(7)
                    .align_y(Alignment::Center),
                )
                .padding([7, 14])
                .style(move |_t, s| pal_edit.secondary_btn_style(s))
                .on_press(actions.on_edit),
                pal.accent_solid,
            ),
            reticle(
                button(
                    row![
                        icons::icon(
                            icons::PIN,
                            14.0,
                            if is_pinned {
                                pal.accent_solid
                            } else {
                                pal.txt_secondary
                            },
                        ),
                        text(if is_pinned {
                            I18n::BtnUnpin.tr(lang)
                        } else {
                            I18n::BtnPin.tr(lang)
                        })
                        .size(13)
                        .font(FONT_LORA_REGULAR),
                    ]
                    .spacing(6)
                    .align_y(Alignment::Center),
                )
                .padding([7, 12])
                .style(move |_t, s| {
                    if is_pinned {
                        pal_pin.active_pill_btn_style(s)
                    } else {
                        pal_pin.secondary_btn_style(s)
                    }
                })
                .on_press(actions.on_toggle_pin),
                pal.accent_solid,
            ),
            reticle(
                button(
                    row![
                        icons::icon(icons::COPY, 14.0, pal.txt_secondary),
                        text(I18n::BtnCopy.tr(lang))
                            .size(13)
                            .font(FONT_LORA_REGULAR),
                    ]
                    .spacing(6)
                    .align_y(Alignment::Center),
                )
                .padding([7, 12])
                .style(move |_t, s| pal_copy.secondary_btn_style(s))
                .on_press(actions.on_copy_entry),
                pal.accent_solid,
            ),
            reticle(
                button(
                    row![
                        icons::icon(icons::TRASH, 14.0, pal.txt_secondary),
                        text(I18n::BtnConfirmDelete.tr(lang))
                            .size(13)
                            .font(FONT_LORA_REGULAR),
                    ]
                    .spacing(6)
                    .align_y(Alignment::Center),
                )
                .padding([7, 12])
                .style(move |_t, s| pal_del.danger_ghost_btn_style(s))
                .on_press(actions.on_delete_entry),
                pal.status_error,
            ),
        ]
        .spacing(8)
        .align_y(Alignment::Center)
        .into()
    };

    let pal_dictate = pal.clone();
    let rec_dict = state.recording_dictation;
    let busy_dict = state.dictation_transcribing;

    let dict_btn_content = if rec_dict {
        row![
            icons::icon(icons::STOP, 13.0, pal.txt_inverse),
            text(format!(
                "{} ({})",
                I18n::BtnStopDictate.tr(lang),
                format_duration(state.recording_secs)
            ))
            .size(12)
            .font(FONT_LORA_SEMIBOLD),
        ]
        .spacing(6)
        .align_y(Alignment::Center)
    } else {
        row![
            icons::icon(icons::MIC, 14.0, pal.txt_primary),
            text(I18n::BtnDictate.tr(lang))
                .size(13)
                .font(FONT_LORA_REGULAR),
        ]
        .spacing(6)
        .align_y(Alignment::Center)
    };

    let mut dict_btn = button(dict_btn_content)
        .padding([7, 12])
        .style(move |_t, s| {
            if rec_dict {
                pal_dictate.recording_btn_style(s)
            } else {
                pal_dictate.secondary_btn_style(s)
            }
        });
    if !busy_dict {
        dict_btn = dict_btn.on_press(actions.on_toggle_dictation);
    }

    let status_pill: Element<'a, Message> = {
        let (label, color) = if busy_dict {
            (I18n::MsgTranscribing.tr(lang), pal.status_warning)
        } else if state.is_dirty {
            (I18n::MsgUnsavedChanges.tr(lang), pal.status_warning)
        } else {
            (I18n::MsgSaved.tr(lang), pal.status_success)
        };
        let border_c = Color { a: 0.45, ..color };
        let bg_c = Color { a: 0.12, ..color };
        container(
            text(label)
                .size(11)
                .font(FONT_LORA_SEMIBOLD)
                .color(color),
        )
        .padding([5, 10])
        .style(move |_| container::Style {
            background: Some(Background::Color(bg_c)),
            border: Border {
                color: border_c,
                width: 1.0,
                radius: Radius::new(99.0),
            },
            ..container::Style::default()
        })
        .into()
    };

    let toolbar = row![
        left_controls,
        Space::new().width(Length::Fill),
        reticle(dict_btn, pal.accent_solid),
        status_pill,
    ]
    .spacing(8)
    .align_y(Alignment::Center);

    let mut content_col = column![
        toolbar,
        rule::horizontal(1).style({
            let pal_r = pal.clone();
            move |_| pal_r.rule_style()
        }),
    ]
    .spacing(12)
    .height(Length::Fill);

    // --- Live Dictation Status Banner ---
    if state.recording_dictation {
        let pal_rec = pal.clone();
        let rec_banner = container(
            row![
                icons::icon(icons::MIC, 16.0, pal.status_error),
                text(format!(
                    "{} — {}",
                    I18n::MsgRecording.tr(lang),
                    format_duration(state.recording_secs)
                ))
                .size(13)
                .font(FONT_LORA_SEMIBOLD)
                .color(pal.status_error),
            ]
            .spacing(10)
            .align_y(Alignment::Center),
        )
        .width(Length::Fill)
        .padding([8, 14])
        .style(move |_| container::Style {
            background: Some(Background::Color(Color {
                a: 0.12,
                ..pal_rec.status_error
            })),
            border: Border {
                color: pal_rec.status_error,
                width: 1.0,
                radius: Radius::new(10.0),
            },
            ..container::Style::default()
        });
        content_col = content_col.push(rec_banner);
    }

    // --- Body: Reading Mode vs Edit Mode ---
    if !state.is_editing {
        let has_title = !entry.title.trim().is_empty();
        let human_date = entry.date.format_human(lang);

        let meta_row = if has_title {
            row![
                icons::icon(icons::CALENDAR, 14.0, pal.accent_solid),
                text(human_date.clone())
                    .size(13)
                    .font(FONT_LORA_SEMIBOLD)
                    .color(pal.accent_solid),
                text(format!("({})", entry.date.to_iso8601()))
                    .size(12)
                    .font(FONT_LORA_REGULAR)
                    .color(pal.txt_secondary),
            ]
            .spacing(8)
            .align_y(Alignment::Center)
        } else {
            row![
                icons::icon(icons::CALENDAR, 14.0, pal.accent_solid),
                text(entry.date.to_iso8601())
                    .size(12)
                    .font(FONT_LORA_REGULAR)
                    .color(pal.txt_secondary),
            ]
            .spacing(8)
            .align_y(Alignment::Center)
        };

        let heading_text = if has_title {
            entry.title.clone()
        } else {
            human_date
        };

        let mut header = column![
            meta_row,
            text(heading_text)
                .size(28)
                .font(FONT_LORA_SEMIBOLD)
                .line_height(text::LineHeight::Relative(1.35))
                .color(pal.txt_primary),
        ]
        .spacing(8);

        if !entry.notebook.is_empty() || !entry.tags.is_empty() {
            let mut tags_row = row![].spacing(6).align_y(Alignment::Center);
            if !entry.notebook.is_empty() {
                let p = pal.clone();
                let nb_owned = entry.notebook.clone();
                tags_row = tags_row.push(
                    button(
                        text(format!("{} · {}", I18n::LblNotebook.tr(lang), entry.notebook))
                            .size(11)
                            .font(FONT_LORA_SEMIBOLD),
                    )
                    .padding([3, 9])
                    .style(move |_t, s| p.secondary_btn_style(s))
                    .on_press((actions.on_select_notebook)(nb_owned)),
                );
            }
            for tag in &entry.tags {
                let p = pal.clone();
                let tag_owned = tag.clone();
                tags_row = tags_row.push(
                    button(
                        text(format!("#{tag}"))
                            .size(11)
                            .font(FONT_LORA_SEMIBOLD),
                    )
                    .padding([3, 9])
                    .style(move |_t, s| p.active_pill_btn_style(s))
                    .on_press((actions.on_select_tag)(tag_owned)),
                );
            }
            header = header.push(tags_row);
        }

        let body_el: Element<'a, Message> = if entry.content.trim().is_empty() {
            container(
                text(I18n::MsgEntryEmpty.tr(lang))
                    .size(17)
                    .font(FONT_LORA_REGULAR)
                    .line_height(text::LineHeight::Relative(EDITORIAL_LINE_HEIGHT))
                    .color(pal.txt_secondary),
            )
            .padding(Padding::from([16, 0]))
            .into()
        } else {
            markdown::view_with(
                state.markdown_items,
                pal.markdown_settings(),
                &EditorialViewer,
            )
            .map(actions.on_link_click)
        };

        // Centered editorial reading column (~68ch / 640px max width)
        let reading_column = container(
            column![
                header,
                rule::horizontal(1).style({
                    let p = pal.clone();
                    move |_| p.rule_style()
                }),
                body_el,
            ]
            .spacing(16)
            .width(Length::Fill),
        )
        .width(Length::Fill)
        .max_width(READING_COLUMN_MAX_WIDTH)
        .padding(Padding::from([14, 12]));

        let pal_scroll = pal.clone();
        content_col = content_col.push(
            scrollable(
                container(reading_column)
                    .width(Length::Fill)
                    .center_x(Length::Fill),
            )
            .width(Length::Fill)
            .height(Length::Fill)
            .direction(scrollable::Direction::Vertical(
                scrollable::Scrollbar::new().width(6).scroller_width(5),
            ))
            .spacing(6)
            .style(move |_t, s| pal_scroll.scrollable_style(s)),
        );
    } else {
        // Edit Mode: Date dropdown trigger + Manual HH:MM:SS time input + Optional Title
        let pal_date_btn = pal.clone();
        let pal_time = pal.clone();
        let pal_title = pal.clone();
        let picker_open = state.date_picker_open;

        let date_btn = reticle(
            button(
                row![
                    icons::icon(
                        icons::CALENDAR,
                        14.0,
                        if picker_open {
                            pal.accent_solid
                        } else {
                            pal.txt_primary
                        },
                    ),
                    text(state.draft_date)
                        .size(13)
                        .font(FONT_LORA_REGULAR),
                ]
                .spacing(7)
                .align_y(Alignment::Center),
            )
            .padding([7, 12])
            .style(move |_t, s| {
                if picker_open {
                    pal_date_btn.active_pill_btn_style(s)
                } else {
                    pal_date_btn.secondary_btn_style(s)
                }
            })
            .on_press(actions.on_toggle_date_picker),
            pal.accent_solid,
        );

        let pal_nb = pal.clone();
        let time_input = text_input("HH:MM:SS", state.draft_time)
            .on_input(actions.on_time_change)
            .font(FONT_LORA_REGULAR)
            .size(13)
            .width(Length::Fixed(96.0))
            .padding([7, 10])
            .style(move |_t, s| pal_time.input_style(s));

        let notebook_input =
            text_input(I18n::PlaceholderNotebook.tr(lang), state.draft_notebook)
                .on_input(actions.on_notebook_change)
                .font(FONT_LORA_REGULAR)
                .size(13)
                .width(Length::Fill)
                .padding([7, 10])
                .style(move |_t, s| pal_nb.input_style(s));

        let meta_row = row![
            text(I18n::LblDate.tr(lang))
                .size(12)
                .font(FONT_LORA_REGULAR)
                .color(pal.txt_secondary),
            date_btn,
            Space::new().width(6),
            text(I18n::LblTime.tr(lang))
                .size(12)
                .font(FONT_LORA_REGULAR)
                .color(pal.txt_secondary),
            time_input,
            Space::new().width(6),
            text(I18n::LblNotebook.tr(lang))
                .size(12)
                .font(FONT_LORA_REGULAR)
                .color(pal.txt_secondary),
            notebook_input,
        ]
        .spacing(8)
        .align_y(Alignment::Center);

        let mut meta_block = column![meta_row].spacing(6).width(Length::Fill);
        if !state.available_notebooks.is_empty() {
            let mut nb_chips = row![].spacing(6).align_y(Alignment::Center);
            let default_active = state.draft_notebook.trim().is_empty();
            let p_def = pal.clone();
            nb_chips = nb_chips.push(
                button(
                    text(I18n::OptDefaultNotebook.tr(lang))
                        .size(11)
                        .font(FONT_LORA_REGULAR),
                )
                .padding([3, 9])
                .style(move |_t, s| {
                    if default_active {
                        p_def.active_pill_btn_style(s)
                    } else {
                        p_def.secondary_btn_style(s)
                    }
                })
                .on_press((actions.on_notebook_change)(String::new())),
            );
            for (nb, _) in state.available_notebooks {
                let active = state.draft_notebook.trim() == nb.as_str();
                let p_nb = pal.clone();
                let nb_owned = nb.clone();
                nb_chips = nb_chips.push(
                    button(text(nb.as_str()).size(11).font(FONT_LORA_REGULAR))
                        .padding([3, 9])
                        .style(move |_t, s| {
                            if active {
                                p_nb.active_pill_btn_style(s)
                            } else {
                                p_nb.secondary_btn_style(s)
                            }
                        })
                        .on_press((actions.on_notebook_change)(nb_owned)),
                );
            }
            meta_block = meta_block.push(
                scrollable(nb_chips)
                    .direction(scrollable::Direction::Horizontal(
                        scrollable::Scrollbar::new().width(3).scroller_width(3),
                    ))
                    .width(Length::Fill),
            );
        }

        let title_input = text_input(I18n::PlaceholderTitle.tr(lang), state.draft_title)
            .on_input(actions.on_title_change)
            .font(FONT_LORA_SEMIBOLD)
            .size(22)
            .padding([9, 12])
            .width(Length::Fill)
            .style(move |_t, s| pal_title.title_input_style(s));

        let edit_main: Element<'a, Message> = if state.is_preview {
            let pal_scroll = pal.clone();
            let preview_body: Element<'a, Message> =
                if state.editor_content.text().trim().is_empty() {
                    container(
                        text(I18n::MsgEntryEmpty.tr(lang))
                            .size(17)
                            .font(FONT_LORA_REGULAR)
                            .line_height(text::LineHeight::Relative(EDITORIAL_LINE_HEIGHT))
                            .color(pal.txt_secondary),
                    )
                    .padding(Padding::from([14, 6]))
                    .into()
                } else {
                    container(
                        markdown::view_with(
                            state.preview_items,
                            pal.markdown_settings(),
                            &EditorialViewer,
                        )
                        .map(actions.on_link_click),
                    )
                    .width(Length::Fill)
                    .max_width(READING_COLUMN_MAX_WIDTH)
                    .padding(Padding::from([8, 4]))
                    .into()
                };

            scrollable(
                container(preview_body)
                    .width(Length::Fill)
                    .center_x(Length::Fill),
            )
            .width(Length::Fill)
            .height(Length::Fill)
            .direction(scrollable::Direction::Vertical(
                scrollable::Scrollbar::new().width(6).scroller_width(5),
            ))
            .spacing(6)
            .style(move |_t, s| pal_scroll.scrollable_style(s))
            .into()
        } else {
            let pal_ed = pal.clone();
            text_editor(state.editor_content)
                .placeholder(I18n::PlaceholderContent.tr(lang))
                .on_action(actions.on_editor_action)
                .font(FONT_LORA_REGULAR)
                .size(17)
                .line_height(text::LineHeight::Relative(EDITORIAL_LINE_HEIGHT))
                .padding(Padding {
                    top: 16.0,
                    right: 28.0,
                    bottom: 16.0,
                    left: 16.0,
                })
                .height(Length::Fill)
                .style(move |_t, s| pal_ed.editor_style(s))
                .into()
        };

        let centered_edit = container(
            column![meta_block, title_input, edit_main]
                .spacing(12)
                .height(Length::Fill)
                .width(Length::Fill),
        )
        .width(Length::Fill)
        .max_width(EDITING_COLUMN_MAX_WIDTH)
        .height(Length::Fill);

        let base_editor = container(centered_edit)
            .width(Length::Fill)
            .height(Length::Fill)
            .center_x(Length::Fill);

        if !state.is_preview {
            let bar_overlay = container(view_right_format_bar(
                pal,
                state.format_bar_reveal,
                actions.on_md_format,
            ))
            .width(Length::Fill)
            .height(Length::Fill)
            .align_x(iced::alignment::Horizontal::Right)
            .align_y(iced::alignment::Vertical::Center)
            .padding(Padding {
                top: 0.0,
                right: 10.0,
                bottom: 0.0,
                left: 0.0,
            });

            content_col = content_col.push(
                iced::widget::stack![base_editor, bar_overlay]
                    .width(Length::Fill)
                    .height(Length::Fill),
            );
        } else {
            content_col = content_col.push(base_editor);
        }
    }

    content_col.into()
}

/// Renders the right-edge Markdown formatting capsule:
/// when `reveal <= 0.08`, it appears as a subtle recessed slot inlaid into the background;
/// as `reveal` approaches `1.0`, it smoothly pops out into a translucent rounded pill.
fn view_right_format_bar<'a, Message: Clone + 'a>(
    pal: &'a ThemePalette,
    reveal: f32,
    on_md_format: fn(MdFormat) -> Message,
) -> Element<'a, Message> {
    let t = reveal.clamp(0.0, 1.0);
    let pal_style = pal.clone();

    if t <= 0.08 {
        let dot_color = Color {
            a: 0.45,
            ..pal.txt_secondary
        };
        let slot_bg = Color {
            a: if pal.is_dark { 0.42 } else { 0.55 },
            ..pal.bg_input
        };
        let inner_border = Color {
            a: 0.45,
            ..pal.border_main
        };
        return container(
            column![
                text("•").size(9).color(dot_color),
                text("•").size(9).color(dot_color),
                text("•").size(9).color(dot_color),
            ]
            .spacing(2)
            .align_x(Alignment::Center),
        )
        .width(Length::Fixed(12.0))
        .height(Length::Fixed(72.0))
        .center_x(Length::Fixed(12.0))
        .center_y(Length::Fixed(72.0))
        .style(move |_| container::Style {
            background: Some(Background::Color(slot_bg)),
            border: Border {
                color: inner_border,
                width: 1.0,
                radius: Radius::new(6.0),
            },
            ..container::Style::default()
        })
        .into();
    }

    let fmt_buttons: [(&'static str, MdFormat); 9] = [
        ("H1", MdFormat::H1),
        ("H2", MdFormat::H2),
        ("B", MdFormat::Bold),
        ("I", MdFormat::Italic),
        (">", MdFormat::Quote),
        ("</>", MdFormat::Code),
        ("•", MdFormat::Bullet),
        ("[ ]", MdFormat::Checkbox),
        ("---", MdFormat::Rule),
    ];

    let content_alpha = ((t - 0.08) / 0.92).clamp(0.0, 1.0);
    let mut col = column![].spacing(4.0 * t + 1.0).align_x(Alignment::Center);
    for (label, fmt) in fmt_buttons {
        let pal_b = pal.clone();
        let lbl_color = Color {
            a: content_alpha,
            ..pal.txt_primary
        };
        col = col.push(
            button(
                text(label)
                    .size(11.5)
                    .font(FONT_LORA_SEMIBOLD)
                    .color(lbl_color),
            )
            .width(Length::Fill)
            .padding([5, 6])
            .style(move |_t, s| {
                let mut st = pal_b.ghost_btn_style(s);
                if let Some(Background::Color(c)) = st.background {
                    st.background = Some(Background::Color(Color {
                        a: c.a * content_alpha,
                        ..c
                    }));
                }
                st
            })
            .on_press(on_md_format(fmt)),
        );
    }

    let capsule_width = 16.0 + 32.0 * t;
    let radius = 8.0 + 10.0 * t;
    let bg_alpha = (0.35 + 0.50 * t).clamp(0.0, 0.88);
    let bg_color = Color {
        a: bg_alpha,
        ..pal_style.bg_input
    };
    let border_color = Color {
        a: 0.35 + 0.45 * t,
        ..pal_style.border_bevel
    };

    container(col)
        .width(Length::Fixed(capsule_width))
        .padding(Padding::from([8.0 * t + 2.0, 5.0 * t + 1.0]))
        .style(move |_| container::Style {
            background: Some(Background::Color(bg_color)),
            border: Border {
                color: border_color,
                width: 1.0,
                radius: Radius::new(radius),
            },
            shadow: iced::Shadow {
                color: Color {
                    a: 0.24 * t,
                    ..Color::BLACK
                },
                offset: iced::Vector::new(-2.0 * t, 4.0 * t),
                blur_radius: 14.0 * t,
            },
            ..container::Style::default()
        })
        .into()
}
