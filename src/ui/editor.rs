use std::collections::HashMap;
use std::sync::Arc;
use iced::border::Radius;
use iced::widget::{
    Space, button, column, container, markdown, row, rule, scrollable, text, text_editor,
    text_input,
};
use iced::{Alignment, Background, Border, Color, Element, Font, Length, Padding};
use crate::core::audio::PlaybackState;
use crate::core::entry::Entry;
use crate::core::i18n::{I18n, Language};
use crate::ui::design::icons;
use crate::ui::design::reticle::reticle;
use crate::ui::design::theme::ThemePalette;
use crate::ui::waveform::WaveformView;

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

pub fn apply_md_format(content: &mut text_editor::Content, fmt: MdFormat) {
    let sel = content.selection().unwrap_or_default();
    let replacement = match fmt {
        MdFormat::H1 => {
            if sel.is_empty() {
                "# ".to_string()
            } else {
                format!("# {sel}")
            }
        }
        MdFormat::H2 => {
            if sel.is_empty() {
                "## ".to_string()
            } else {
                format!("## {sel}")
            }
        }
        MdFormat::Bold => {
            if sel.is_empty() {
                "**text**".to_string()
            } else {
                format!("**{sel}**")
            }
        }
        MdFormat::Italic => {
            if sel.is_empty() {
                "*text*".to_string()
            } else {
                format!("*{sel}*")
            }
        }
        MdFormat::Quote => {
            if sel.is_empty() {
                "> ".to_string()
            } else {
                sel.lines()
                    .map(|l| format!("> {l}"))
                    .collect::<Vec<_>>()
                    .join("\n")
            }
        }
        MdFormat::Code => {
            if sel.contains('\n') {
                format!("```\n{sel}\n```")
            } else if sel.is_empty() {
                "`code`".to_string()
            } else {
                format!("`{sel}`")
            }
        }
        MdFormat::Bullet => {
            if sel.is_empty() {
                "- ".to_string()
            } else {
                sel.lines()
                    .map(|l| format!("- {l}"))
                    .collect::<Vec<_>>()
                    .join("\n")
            }
        }
        MdFormat::Checkbox => {
            if sel.is_empty() {
                "- [ ] ".to_string()
            } else {
                sel.lines()
                    .map(|l| format!("- [ ] {l}"))
                    .collect::<Vec<_>>()
                    .join("\n")
            }
        }
        MdFormat::Rule => "\n---\n".to_string(),
    };

    content.perform(text_editor::Action::Edit(text_editor::Edit::Paste(
        Arc::new(replacement),
    )));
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
    pub editor_content: &'a text_editor::Content,
    pub markdown_items: &'a [markdown::Item],
    pub preview_items: &'a [markdown::Item],
    pub lang: Language,
    pub pal: &'a ThemePalette,
    pub ui_font: Font,
    pub ui_semibold: Font,
    pub mono_font: Font,
    pub recording_voice: bool,
    pub recording_dictation: bool,
    pub recording_secs: u32,
    pub live_levels: &'a [f32],
    pub dictation_transcribing: bool,
    pub transcribing_voice_id: Option<u64>,
    pub playback: &'a PlaybackState,
    pub waveform_peaks: &'a HashMap<u64, Vec<f32>>,
}

pub struct EditorActions<Message> {
    pub on_new_entry: Message,
    pub on_edit: Message,
    pub on_save: Message,
    pub on_cancel_edit: Message,
    pub on_toggle_preview: Message,
    pub on_delete_entry: Message,
    pub on_toggle_date_picker: Message,
    pub on_toggle_voice_record: Message,
    pub on_toggle_dictation: Message,
    pub on_title_change: fn(String) -> Message,
    pub on_time_change: fn(String) -> Message,
    pub on_editor_action: fn(text_editor::Action) -> Message,
    pub on_md_format: fn(MdFormat) -> Message,
    pub on_link_click: fn(markdown::Uri) -> Message,
    pub on_voice_play: fn(u64) -> Message,
    pub on_voice_seek: fn(u64, f32) -> Message,
    pub on_voice_transcribe: fn(u64) -> Message,
    pub on_voice_delete: fn(u64) -> Message,
    pub on_insert_transcript: fn(String) -> Message,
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
                    .size(15)
                    .font(state.ui_font)
                    .color(pal.txt_secondary),
                reticle(
                    button(
                        row![
                            icons::icon(icons::PLUS, 15.0, pal.txt_inverse),
                            text(I18n::BtnAddEntry.tr(lang))
                                .size(13)
                                .font(state.ui_semibold),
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
                            .font(state.ui_semibold),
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
                            .font(state.ui_font),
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
                            .font(state.ui_font),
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
        let pal_del = pal.clone();
        row![
            reticle(
                button(
                    row![
                        icons::icon(icons::EDIT, 14.0, pal.txt_primary),
                        text(I18n::BtnEdit.tr(lang))
                            .size(13)
                            .font(state.ui_semibold),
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
                        icons::icon(icons::TRASH, 14.0, pal.txt_secondary),
                        text(I18n::BtnConfirmDelete.tr(lang))
                            .size(13)
                            .font(state.ui_font),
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

    let pal_voice = pal.clone();
    let pal_dictate = pal.clone();
    let rec_voice = state.recording_voice;
    let rec_dict = state.recording_dictation;
    let busy_dict = state.dictation_transcribing;

    let voice_btn_content = if rec_voice {
        row![
            icons::icon(icons::STOP, 13.0, pal.txt_inverse),
            text(format!(
                "{} ({})",
                I18n::BtnStopRecording.tr(lang),
                format_duration(state.recording_secs)
            ))
            .size(12)
            .font(state.mono_font),
        ]
        .spacing(6)
        .align_y(Alignment::Center)
    } else {
        row![
            icons::icon(icons::WAVEFORM, 14.0, pal.txt_primary),
            text(I18n::BtnRecordVoice.tr(lang))
                .size(12)
                .font(state.ui_font),
        ]
        .spacing(6)
        .align_y(Alignment::Center)
    };

    let mut voice_btn = button(voice_btn_content)
        .padding([7, 11])
        .style(move |_t, s| {
            if rec_voice {
                pal_voice.recording_btn_style(s)
            } else {
                pal_voice.secondary_btn_style(s)
            }
        });
    if !rec_dict && !busy_dict {
        voice_btn = voice_btn.on_press(actions.on_toggle_voice_record);
    }

    let dict_btn_content = if rec_dict {
        row![
            icons::icon(icons::STOP, 13.0, pal.txt_inverse),
            text(format!(
                "{} ({})",
                I18n::BtnStopDictate.tr(lang),
                format_duration(state.recording_secs)
            ))
            .size(12)
            .font(state.mono_font),
        ]
        .spacing(6)
        .align_y(Alignment::Center)
    } else {
        row![
            icons::icon(icons::MIC, 14.0, pal.txt_primary),
            text(I18n::BtnDictate.tr(lang))
                .size(12)
                .font(state.ui_font),
        ]
        .spacing(6)
        .align_y(Alignment::Center)
    };

    let mut dict_btn = button(dict_btn_content)
        .padding([7, 11])
        .style(move |_t, s| {
            if rec_dict {
                pal_dictate.recording_btn_style(s)
            } else {
                pal_dictate.secondary_btn_style(s)
            }
        });
    if !rec_voice && !busy_dict {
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
        container(text(label).size(11).font(state.ui_semibold).color(color))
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
        reticle(voice_btn, pal.accent_solid),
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

    // --- Live Recording Waveform Banner ---
    if state.recording_voice || state.recording_dictation {
        let pal_rec = pal.clone();
        let rec_banner = container(
            row![
                icons::icon(icons::MIC, 16.0, pal.status_error),
                text(format!(
                    "{} {}",
                    I18n::MsgRecording.tr(lang),
                    format_duration(state.recording_secs)
                ))
                .size(13)
                .font(state.mono_font)
                .color(pal.status_error),
                WaveformView::live(state.live_levels, pal.status_error, pal.border_main)
                    .into_element(32.0),
            ]
            .spacing(12)
            .align_y(Alignment::Center),
        )
        .width(Length::Fill)
        .padding([8, 12])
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
                    .font(state.mono_font)
                    .color(pal.accent_solid),
                text(format!("({})", entry.date.get_date()))
                    .size(12)
                    .font(state.mono_font)
                    .color(pal.txt_secondary),
            ]
            .spacing(8)
            .align_y(Alignment::Center)
        } else {
            row![
                icons::icon(icons::CALENDAR, 14.0, pal.accent_solid),
                text(entry.date.get_date())
                    .size(12)
                    .font(state.mono_font)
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

        let header = column![
            meta_row,
            text(heading_text)
                .size(24)
                .font(state.ui_semibold)
                .color(pal.txt_primary),
        ]
        .spacing(6);

        let body_el: Element<'a, Message> = if entry.content.trim().is_empty() {
            container(
                text(I18n::MsgEntryEmpty.tr(lang))
                    .size(15)
                    .font(state.ui_font)
                    .color(pal.txt_secondary),
            )
            .padding(Padding::from([18, 4]))
            .into()
        } else {
            container(
                markdown::view(state.markdown_items, pal.markdown_settings(state.ui_font))
                    .map(actions.on_link_click),
            )
            .width(Length::Fill)
            .padding(Padding::from([6, 4]))
            .into()
        };

        let pal_scroll = pal.clone();
        content_col = content_col.push(header).push(
            scrollable(body_el)
                .width(Length::Fill)
                .height(Length::Fill)
                .direction(scrollable::Direction::Vertical(
                    scrollable::Scrollbar::new().width(6).scroller_width(5),
                ))
                .spacing(6)
                .style(move |_t, s| pal_scroll.scrollable_style(s)),
        );
    } else {
        // Edit Mode: Date dropdown trigger + Manual HH:MM time input + Optional Title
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
                        .font(state.mono_font),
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

        let time_input = text_input("HH:MM", state.draft_time)
            .on_input(actions.on_time_change)
            .font(state.mono_font)
            .size(13)
            .width(Length::Fixed(84.0))
            .padding([7, 10])
            .style(move |_t, s| pal_time.input_style(s));

        let meta_row = row![
            text(I18n::LblDate.tr(lang))
                .size(12)
                .font(state.ui_font)
                .color(pal.txt_secondary),
            date_btn,
            Space::new().width(8),
            text(I18n::LblTime.tr(lang))
                .size(12)
                .font(state.ui_font)
                .color(pal.txt_secondary),
            time_input,
        ]
        .spacing(8)
        .align_y(Alignment::Center);

        let title_input = text_input(I18n::PlaceholderTitle.tr(lang), state.draft_title)
            .on_input(actions.on_title_change)
            .font(state.ui_semibold)
            .size(20)
            .padding([9, 12])
            .width(Length::Fill)
            .style(move |_t, s| pal_title.title_input_style(s));

        content_col = content_col.push(meta_row).push(title_input);

        if state.is_preview {
            let pal_scroll = pal.clone();
            let preview_body: Element<'a, Message> = if state.editor_content.text().trim().is_empty()
            {
                container(
                    text(I18n::MsgEntryEmpty.tr(lang))
                        .size(15)
                        .font(state.ui_font)
                        .color(pal.txt_secondary),
                )
                .padding(Padding::from([14, 6]))
                .into()
            } else {
                container(
                    markdown::view(state.preview_items, pal.markdown_settings(state.ui_font))
                        .map(actions.on_link_click),
                )
                .width(Length::Fill)
                .padding(Padding::from([6, 4]))
                .into()
            };

            content_col = content_col.push(
                scrollable(preview_body)
                    .width(Length::Fill)
                    .height(Length::Fill)
                    .direction(scrollable::Direction::Vertical(
                        scrollable::Scrollbar::new().width(6).scroller_width(5),
                    ))
                    .spacing(6)
                    .style(move |_t, s| pal_scroll.scrollable_style(s)),
            );
        } else {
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
            let mut md_bar = row![].spacing(5).align_y(Alignment::Center);
            for (label, fmt) in fmt_buttons {
                let pal_b = pal.clone();
                md_bar = md_bar.push(
                    button(
                        text(label)
                            .size(12)
                            .font(state.mono_font),
                    )
                    .padding([4, 9])
                    .style(move |_t, s| pal_b.secondary_btn_style(s))
                    .on_press((actions.on_md_format)(fmt)),
                );
            }

            let pal_ed = pal.clone();
            let editor_widget = text_editor(state.editor_content)
                .placeholder(I18n::PlaceholderContent.tr(lang))
                .on_action(actions.on_editor_action)
                .font(state.ui_font)
                .size(15)
                .padding(14)
                .height(Length::Fill)
                .style(move |_t, s| pal_ed.editor_style(s));

            content_col = content_col.push(md_bar).push(editor_widget);
        }
    }

    // --- Voice Notes Dock ---
    if !entry.voice_notes.is_empty() {
        let mut vn_col = column![].spacing(8).width(Length::Fill);

        for vn in &entry.voice_notes {
            let is_active = state.playback.active_voice_id == Some(vn.id);
            let is_playing = is_active && state.playback.is_playing;
            let total_secs = if is_active && state.playback.duration_secs > 0.0 {
                state.playback.duration_secs.round() as u32
            } else {
                vn.duration_secs
            };
            let cur_secs = if is_active {
                state.playback.position_secs.round() as u32
            } else {
                0
            };
            let progress = if is_active && state.playback.duration_secs > 0.0 {
                (state.playback.position_secs / state.playback.duration_secs).clamp(0.0, 1.0)
            } else {
                0.0
            };

            let peaks: &[f32] = state
                .waveform_peaks
                .get(&vn.id)
                .map(|v| v.as_slice())
                .unwrap_or(&[]);

            let pal_play = pal.clone();
            let pal_stt = pal.clone();
            let pal_del = pal.clone();
            let pal_card = pal.clone();
            let vn_id = vn.id;
            let seek_fn = actions.on_voice_seek;
            let is_transcribing = state.transcribing_voice_id == Some(vn_id);

            let play_btn = reticle(
                button(icons::icon(
                    if is_playing { icons::PAUSE } else { icons::PLAY },
                    13.0,
                    if is_playing {
                        pal.accent_solid
                    } else {
                        pal.txt_primary
                    },
                ))
                .padding([6, 9])
                .style(move |_t, s| {
                    if is_playing {
                        pal_play.active_pill_btn_style(s)
                    } else {
                        pal_play.secondary_btn_style(s)
                    }
                })
                .on_press((actions.on_voice_play)(vn_id)),
                pal.accent_solid,
            );

            let wave = WaveformView::playback(
                peaks,
                progress,
                pal.accent_solid,
                pal.border_main,
                pal.txt_primary,
                move |ratio| seek_fn(vn_id, ratio),
            )
            .into_element(32.0);

            let time_txt = if is_active {
                format!(
                    "{} / {}",
                    format_duration(cur_secs),
                    format_duration(total_secs)
                )
            } else {
                format_duration(total_secs)
            };

            let mut stt_btn = button(
                row![
                    icons::icon(icons::MIC, 13.0, pal.txt_primary),
                    text(if is_transcribing {
                        "..."
                    } else {
                        I18n::BtnTranscribe.tr(lang)
                    })
                    .size(11)
                    .font(state.ui_font),
                ]
                .spacing(5)
                .align_y(Alignment::Center),
            )
            .padding([5, 9])
            .style(move |_t, s| pal_stt.secondary_btn_style(s));

            if state.transcribing_voice_id.is_none() && !state.dictation_transcribing {
                stt_btn = stt_btn.on_press((actions.on_voice_transcribe)(vn_id));
            }

            let del_btn = button(icons::icon(icons::TRASH, 13.0, pal.txt_secondary))
                .padding([6, 8])
                .style(move |_t, s| pal_del.danger_ghost_btn_style(s))
                .on_press((actions.on_voice_delete)(vn_id));

            let top_row = row![
                play_btn,
                wave,
                text(time_txt)
                    .size(11)
                    .font(state.mono_font)
                    .color(pal.txt_secondary),
                reticle(stt_btn, pal.accent_solid),
                del_btn,
            ]
            .spacing(10)
            .align_y(Alignment::Center);

            let mut card_inner = column![top_row].spacing(8).width(Length::Fill);

            if let Some(tr_text) = vn.transcript.as_ref().filter(|t| !t.trim().is_empty()) {
                let pal_ins = pal.clone();
                let insert_text = tr_text.clone();
                let tr_row = row![
                    text(format!("{}: {}", I18n::MsgTranscript.tr(lang), tr_text))
                        .size(12)
                        .font(state.ui_font)
                        .color(pal.txt_secondary)
                        .width(Length::Fill),
                    button(text("+").size(12).font(state.mono_font))
                        .padding([3, 9])
                        .style(move |_t, s| pal_ins.secondary_btn_style(s))
                        .on_press((actions.on_insert_transcript)(insert_text)),
                ]
                .spacing(8)
                .align_y(Alignment::Center);

                card_inner = card_inner.push(tr_row);
            }

            vn_col = vn_col.push(
                container(card_inner)
                    .width(Length::Fill)
                    .padding([8, 12])
                    .style(move |_| pal_card.card_style(is_active)),
            );
        }

        let pal_dock_scroll = pal.clone();
        let dock_header = row![
            icons::icon(icons::WAVEFORM, 14.0, pal.accent_solid),
            text(I18n::MsgVoiceNotes.tr(lang))
                .size(12)
                .font(state.ui_semibold)
                .color(pal.txt_secondary),
            text(format!("({})", entry.voice_notes.len()))
                .size(11)
                .font(state.mono_font)
                .color(pal.txt_secondary),
        ]
        .spacing(6)
        .align_y(Alignment::Center);

        content_col = content_col
            .push(rule::horizontal(1).style({
                let pal_r = pal.clone();
                move |_| pal_r.rule_style()
            }))
            .push(dock_header)
            .push(
                container(
                    scrollable(vn_col)
                        .direction(scrollable::Direction::Vertical(
                            scrollable::Scrollbar::new().width(6).scroller_width(5),
                        ))
                        .spacing(6)
                        .style(move |_t, s| pal_dock_scroll.scrollable_style(s)),
                )
                .max_height(185.0)
                .width(Length::Fill),
            );
    }

    content_col.into()
}
