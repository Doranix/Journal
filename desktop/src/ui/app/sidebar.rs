//! Sidebar panel: search, lightweight notebook filter, calendar toggle, 2-line entry cards,
//! zero-clutter multi-select batch action bar, and quiet sync timestamp footer.

use iced::border::Radius;
use iced::widget::{
    Space, button, column, container, row, rule, scrollable, text, text_input,
};
use iced::{Alignment, Background, Border, Color, Element, Length, Shadow};

use crate::core::i18n::{I18n, Language};
use crate::ui::app::{AppState, Message, preview_snippet, truncate_chars};
use crate::ui::calendar::calendar_island;
use crate::ui::data_modals::ExportScope;
use crate::ui::design::fonts::{FONT_LORA_REGULAR, FONT_LORA_SEMIBOLD};
use crate::ui::design::icons;
use crate::ui::design::reticle::reticle;
use crate::ui::design::theme::ThemePalette;

impl AppState {
    pub(super) fn view_sidebar<'a>(
        &'a self,
        pal: &ThemePalette,
        lang: Language,
    ) -> Element<'a, Message> {
        let pal_new = pal.clone();
        let pal_cal = pal.clone();
        let pal_search = pal.clone();
        let pal_clr = pal.clone();
        let pal_side = pal.clone();
        let pal_scroll = pal.clone();
        let show_cal = self.show_calendar;

        let top_actions = row![
            reticle(
                button(
                    row![
                        icons::icon(icons::PLUS, 14.0, pal.txt_inverse),
                        text(I18n::BtnAddEntry.tr(lang))
                            .size(13)
                            .font(FONT_LORA_SEMIBOLD),
                    ]
                    .spacing(7)
                    .align_y(Alignment::Center),
                )
                .width(Length::Fill)
                .padding([8, 12])
                .style(move |_t, s| pal_new.primary_btn_style(s))
                .on_press(Message::NewEntryClicked),
                pal.accent_solid,
            ),
            reticle(
                button(icons::icon(
                    icons::CALENDAR,
                    16.0,
                    if show_cal || self.selected_day.is_some() {
                        pal.accent_solid
                    } else {
                        pal.txt_primary
                    },
                ))
                .padding([8, 10])
                .style(move |_t, s| {
                    if show_cal {
                        pal_cal.active_pill_btn_style(s)
                    } else {
                        pal_cal.secondary_btn_style(s)
                    }
                })
                .on_press(Message::ToggleCalendar),
                pal.accent_solid,
            ),
        ]
        .spacing(8)
        .align_y(Alignment::Center);

        let mut search_bar = row![
            icons::icon(icons::SEARCH, 14.0, pal.txt_secondary),
            text_input(I18n::PlaceholderSearch.tr(lang), &self.search_query)
                .id(self.search_id.clone())
                .on_input(Message::SearchChanged)
                .font(FONT_LORA_REGULAR)
                .size(13)
                .padding([7, 8])
                .width(Length::Fill)
                .style(move |_t, s| pal_search.input_style(s)),
        ]
        .spacing(6)
        .align_y(Alignment::Center);

        if !self.search_query.is_empty() {
            search_bar = search_bar.push(
                button(icons::icon(icons::CLOSE, 12.0, pal.txt_secondary))
                    .padding([6, 7])
                    .style(move |_t, s| pal_clr.ghost_btn_style(s))
                    .on_press(Message::ClearSearch),
            );
        }

        let filtered = self.filtered_entries();
        let pal_sel_btn = pal.clone();
        let sel_mode = self.selection_mode;

        let mut header_row = row![
            text(I18n::SidebarTitle.tr(lang))
                .size(12)
                .font(FONT_LORA_SEMIBOLD)
                .color(pal.txt_secondary),
            Space::new().width(Length::Fill),
        ]
        .spacing(5)
        .align_y(Alignment::Center);

        if let Some((y, m, d)) = self.selected_day {
            let pal_chip = pal.clone();
            header_row = header_row.push(
                button(
                    text(format!("{y:04}-{m:02}-{d:02} ×"))
                        .size(11)
                        .font(FONT_LORA_REGULAR),
                )
                .padding([3, 8])
                .style(move |_t, s| pal_chip.active_pill_btn_style(s))
                .on_press(Message::CalShowAll),
            );
        }

        if let Some(ref tag) = self.selected_tag {
            let pal_tag = pal.clone();
            header_row = header_row.push(
                button(text(format!("#{tag} ×")).size(11).font(FONT_LORA_SEMIBOLD))
                    .padding([3, 8])
                    .style(move |_t, s| pal_tag.active_pill_btn_style(s))
                    .on_press(Message::SelectTagFilter(None)),
            );
        }

        // Quick category export shortcut when viewing a notebook or #tag
        if self.selected_notebook.is_some() || self.selected_tag.is_some() {
            let scope = if let Some(ref tag) = self.selected_tag {
                ExportScope::Tag(tag.clone())
            } else {
                ExportScope::Notebook(self.selected_notebook.clone().unwrap_or_default())
            };
            let p_exp = pal.clone();
            header_row = header_row.push(
                button(icons::icon(icons::EXPORT, 12.0, pal.accent_solid))
                    .padding([3, 6])
                    .style(move |_t, s| p_exp.ghost_btn_style(s))
                    .on_press(Message::OpenExportModal(Some(scope))),
            );
        }

        header_row = header_row.push(
            button(icons::icon(
                icons::CHECK_SQUARE,
                13.0,
                if sel_mode {
                    pal.accent_solid
                } else {
                    pal.txt_secondary
                },
            ))
            .padding([3, 6])
            .style(move |_t, s| {
                if sel_mode {
                    pal_sel_btn.active_pill_btn_style(s)
                } else {
                    pal_sel_btn.ghost_btn_style(s)
                }
            })
            .on_press(Message::ToggleSelectionMode),
        );

        header_row = header_row.push(
            container(
                text(format!("{}", filtered.len()))
                    .size(11)
                    .font(FONT_LORA_SEMIBOLD)
                    .color(pal.accent_solid),
            )
            .padding([2, 8])
            .style({
                let p = pal.clone();
                move |_| container::Style {
                    background: Some(Background::Color(p.accent_soft)),
                    border: Border {
                        color: Color {
                            a: 0.4,
                            ..p.accent_solid
                        },
                        width: 1.0,
                        radius: Radius::new(99.0),
                    },
                    ..container::Style::default()
                }
            }),
        );

        let mut list_col = column![].spacing(7).width(Length::Fill);

        if filtered.is_empty() {
            let empty_msg = if self.journal.entries.is_empty() {
                I18n::MsgNoEntries.tr(lang)
            } else {
                I18n::MsgNotFound.tr(lang)
            };
            list_col = list_col.push(
                container(
                    text(empty_msg)
                        .size(13)
                        .font(FONT_LORA_REGULAR)
                        .color(pal.txt_secondary),
                )
                .width(Length::Fill)
                .center_x(Length::Fill)
                .padding([24, 8]),
            );
        } else {
            for entry in filtered {
                let is_checked = self.selected_ids.contains(&entry.id);
                let is_sel = if sel_mode {
                    is_checked
                } else {
                    self.selected_id == Some(entry.id)
                };
                let pal_card = pal.clone();
                let has_title = !entry.title.trim().is_empty();
                let snippet = preview_snippet(&entry.content, 52);

                let mut card_body = if has_title {
                    let mut date_line = row![
                        text(entry.date.date_input_value())
                            .size(11)
                            .font(FONT_LORA_REGULAR)
                            .color(if is_sel {
                                pal.accent_solid
                            } else {
                                pal.txt_secondary
                            }),
                    ]
                    .spacing(6)
                    .align_y(Alignment::Center);
                    if self.selected_notebook.is_none() && !entry.notebook.is_empty() {
                        date_line = date_line.push(
                            text(format!("· {}", truncate_chars(&entry.notebook, 16)))
                                .size(11)
                                .font(FONT_LORA_SEMIBOLD)
                                .color(pal.accent_solid),
                        );
                    }
                    date_line = date_line.push(Space::new().width(Length::Fill));
                    if entry.is_pinned {
                        date_line = date_line.push(icons::icon(icons::PIN, 11.0, pal.accent_solid));
                    }
                    // Allow up to ~2 wrapped lines so series titles like "... - день 4" never cut off.
                    column![
                        date_line,
                        text(truncate_chars(&entry.title, 76))
                            .size(14)
                            .font(FONT_LORA_SEMIBOLD)
                            .line_height(text::LineHeight::Relative(1.25))
                            .color(pal.txt_primary),
                    ]
                    .spacing(3)
                    .width(Length::Fill)
                } else {
                    let mut date_line = row![
                        text(entry.date.format_human(lang))
                            .size(14)
                            .font(FONT_LORA_SEMIBOLD)
                            .color(if is_sel {
                                pal.accent_solid
                            } else {
                                pal.txt_primary
                            }),
                    ]
                    .spacing(6)
                    .align_y(Alignment::Center);
                    if self.selected_notebook.is_none() && !entry.notebook.is_empty() {
                        date_line = date_line.push(
                            text(format!("· {}", truncate_chars(&entry.notebook, 14)))
                                .size(11)
                                .font(FONT_LORA_SEMIBOLD)
                                .color(pal.accent_solid),
                        );
                    }
                    date_line = date_line.push(Space::new().width(Length::Fill));
                    if entry.is_pinned {
                        date_line = date_line.push(icons::icon(icons::PIN, 12.0, pal.accent_solid));
                    }
                    column![date_line].spacing(3).width(Length::Fill)
                };

                if !snippet.is_empty() {
                    card_body = card_body.push(
                        text(snippet)
                            .size(12)
                            .font(FONT_LORA_REGULAR)
                            .color(pal.txt_secondary),
                    );
                }

                let inner: Element<'a, Message> = if sel_mode {
                    let check_box = container(if is_checked {
                        icons::icon(icons::CHECK, 11.0, pal.txt_inverse)
                    } else {
                        Space::new().width(11).height(11).into()
                    })
                    .width(Length::Fixed(18.0))
                    .height(Length::Fixed(18.0))
                    .center_x(Length::Fixed(18.0))
                    .center_y(Length::Fixed(18.0))
                    .style({
                        let p = pal.clone();
                        move |_| container::Style {
                            background: Some(Background::Color(if is_checked {
                                p.accent_solid
                            } else {
                                Color::TRANSPARENT
                            })),
                            border: Border {
                                color: if is_checked {
                                    p.accent_solid
                                } else {
                                    p.border_main
                                },
                                width: 1.4,
                                radius: Radius::new(5.0),
                            },
                            ..container::Style::default()
                        }
                    });
                    row![check_box, card_body]
                        .spacing(8)
                        .align_y(Alignment::Center)
                        .into()
                } else {
                    card_body.into()
                };

                let card = container(inner)
                    .width(Length::Fill)
                    .padding([9, 11])
                    .style(move |_| pal_card.card_style(is_sel));

                let press_msg = if sel_mode {
                    Message::ToggleSelectEntry(entry.id)
                } else {
                    Message::SelectEntry(entry.id)
                };

                let item_btn = reticle(
                    button(card)
                        .width(Length::Fill)
                        .padding(0)
                        .style(|_, _| button::Style {
                            background: None,
                            border: Border::default(),
                            shadow: Shadow::default(),
                            text_color: Color::WHITE,
                            snap: true,
                        })
                        .on_press(press_msg),
                    pal.accent_solid,
                );

                list_col = list_col.push(item_btn);
            }
        }

        let mut side_col = column![top_actions, search_bar]
            .spacing(10)
            .height(Length::Fill);

        if !self.cached_notebooks.is_empty() || self.selected_notebook.is_some() {
            let mut nb_row = row![].spacing(5).align_y(Alignment::Center);

            let all_sel = self.selected_notebook.is_none();
            let p_all = pal.clone();
            nb_row = nb_row.push(
                button(
                    text(I18n::OptAllNotebooks.tr(lang))
                        .size(11)
                        .font(FONT_LORA_SEMIBOLD),
                )
                .padding([3, 9])
                .style(move |_t, s| {
                    if all_sel {
                        p_all.active_pill_btn_style(s)
                    } else {
                        p_all.secondary_btn_style(s)
                    }
                })
                .on_press(Message::SelectNotebookFilter(None)),
            );

            let def_sel = self.selected_notebook.as_deref() == Some("");
            let p_def = pal.clone();
            nb_row = nb_row.push(
                button(
                    text(I18n::OptDefaultNotebook.tr(lang))
                        .size(11)
                        .font(FONT_LORA_REGULAR),
                )
                .padding([3, 9])
                .style(move |_t, s| {
                    if def_sel {
                        p_def.active_pill_btn_style(s)
                    } else {
                        p_def.secondary_btn_style(s)
                    }
                })
                .on_press(Message::SelectNotebookFilter(Some(String::new()))),
            );

            for (nb, _) in &self.cached_notebooks {
                let is_nb = self.selected_notebook.as_deref() == Some(nb.as_str());
                let p_nb = pal.clone();
                let nb_owned = nb.clone();
                nb_row = nb_row.push(
                    button(text(nb.as_str()).size(11).font(FONT_LORA_REGULAR))
                        .padding([3, 9])
                        .style(move |_t, s| {
                            if is_nb {
                                p_nb.active_pill_btn_style(s)
                            } else {
                                p_nb.secondary_btn_style(s)
                            }
                        })
                        .on_press(Message::SelectNotebookFilter(Some(nb_owned))),
                );
            }

            side_col = side_col.push(
                scrollable(nb_row)
                    .direction(scrollable::Direction::Horizontal(
                        scrollable::Scrollbar::new().width(3).scroller_width(3),
                    ))
                    .width(Length::Fill),
            );
        }

        if show_cal {
            side_col = side_col.push(calendar_island(
                pal,
                lang,
                self.cal_year,
                self.cal_month,
                self.selected_day,
                &self.journal.entries,
                Message::CalPrevMonth,
                Message::CalNextMonth,
                Message::CalSelectDay,
                Message::CalToday,
                Message::CalShowAll,
            ));
        }

        side_col = side_col
            .push(rule::horizontal(1).style({
                let p = pal.clone();
                move |_| p.rule_style()
            }))
            .push(header_row)
            .push(
                scrollable(list_col)
                    .width(Length::Fill)
                    .height(Length::Fill)
                    .direction(scrollable::Direction::Vertical(
                        scrollable::Scrollbar::new().width(6).scroller_width(5),
                    ))
                    .spacing(6)
                    .style(move |_t, s| pal_scroll.scrollable_style(s)),
            );

        // Batch action bar (only visible in Selection Mode)
        if sel_mode {
            side_col = side_col.push(self.view_batch_bar(pal, lang));
        } else if !self.sync_peers.is_empty() {
            // Quiet sync status footer showing when data was last synced (v4 #2)
            let sync_label = match &self.last_sync_time {
                Some(hhmm) => format!("{} · {hhmm}", I18n::LblLastSynced.tr(lang)),
                None => I18n::LblNeverSynced.tr(lang).to_string(),
            };
            let p_sync = pal.clone();
            side_col = side_col.push(
                button(
                    row![
                        icons::icon(icons::SYNC, 12.0, pal.accent_solid),
                        text(sync_label)
                            .size(11)
                            .font(FONT_LORA_REGULAR)
                            .color(pal.txt_secondary),
                    ]
                    .spacing(6)
                    .align_y(Alignment::Center),
                )
                .width(Length::Fill)
                .padding([5, 8])
                .style(move |_t, s| p_sync.ghost_btn_style(s))
                .on_press(Message::OpenSync),
            );
        }

        container(side_col)
            .width(Length::Fixed(304.0))
            .height(Length::Fill)
            .padding(12)
            .style(move |_| pal_side.island_style())
            .into()
    }

    fn view_batch_bar<'a>(
        &'a self,
        pal: &ThemePalette,
        lang: Language,
    ) -> Element<'a, Message> {
        let count = self.selected_ids.len();
        let pal_box = pal.clone();
        let p_all = pal.clone();
        let p_clr = pal.clone();
        let p_exp = pal.clone();
        let p_pin = pal.clone();
        let p_del = pal.clone();
        let p_in = pal.clone();
        let p_mv = pal.clone();

        let top = row![
            text(format!("{}: {count}", I18n::LblSelectedCount.tr(lang)))
                .size(11)
                .font(FONT_LORA_SEMIBOLD)
                .color(pal.accent_solid),
            Space::new().width(Length::Fill),
            button(
                text(I18n::BtnSelectAll.tr(lang))
                    .size(11)
                    .font(FONT_LORA_REGULAR),
            )
            .padding([3, 7])
            .style(move |_t, s| p_all.secondary_btn_style(s))
            .on_press(Message::SelectAllFiltered),
            button(icons::icon(icons::CLOSE, 11.0, pal.txt_secondary))
                .padding([3, 6])
                .style(move |_t, s| p_clr.ghost_btn_style(s))
                .on_press(Message::ClearSelection),
        ]
        .spacing(5)
        .align_y(Alignment::Center);

        let mut exp_btn = button(
            row![
                icons::icon(icons::EXPORT, 12.0, pal.txt_inverse),
                text(I18n::BtnExport.tr(lang))
                    .size(11)
                    .font(FONT_LORA_SEMIBOLD),
            ]
            .spacing(5)
            .align_y(Alignment::Center),
        )
        .padding([5, 9])
        .style(move |_t, s| p_exp.primary_btn_style(s));
        let mut pin_btn = button(icons::icon(icons::PIN, 12.0, pal.txt_primary))
            .padding([5, 8])
            .style(move |_t, s| p_pin.secondary_btn_style(s));
        let mut del_btn = button(icons::icon(icons::TRASH, 12.0, pal.status_error))
            .padding([5, 8])
            .style(move |_t, s| p_del.danger_ghost_btn_style(s));
        let mut mv_btn = button(
            text(I18n::BtnMoveNotebook.tr(lang))
                .size(11)
                .font(FONT_LORA_REGULAR),
        )
        .padding([5, 8])
        .style(move |_t, s| p_mv.secondary_btn_style(s));

        if count > 0 {
            exp_btn = exp_btn.on_press(Message::OpenExportModal(Some(ExportScope::Selected)));
            pin_btn = pin_btn.on_press(Message::BatchPinSelected);
            del_btn = del_btn.on_press(Message::BatchDeleteClicked);
            mv_btn = mv_btn.on_press(Message::BatchApplyNotebook);
        }

        let actions = row![exp_btn, pin_btn, del_btn]
            .spacing(5)
            .align_y(Alignment::Center);

        let move_row = row![
            text_input(I18n::LblNotebook.tr(lang), &self.batch_notebook_draft)
                .on_input(Message::BatchNotebookDraftChanged)
                .font(FONT_LORA_REGULAR)
                .size(11)
                .padding([5, 7])
                .width(Length::Fill)
                .style(move |_t, s| p_in.input_style(s)),
            mv_btn,
        ]
        .spacing(5)
        .align_y(Alignment::Center);

        container(column![top, actions, move_row].spacing(6))
            .width(Length::Fill)
            .padding(8)
            .style(move |_| pal_box.card_style(true))
            .into()
    }
}
