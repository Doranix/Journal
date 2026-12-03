use std::collections::HashSet;
use chrono::{Datelike, NaiveDate};
use iced::border::Radius;
use iced::widget::{Space, button, column, container, row, text};
use iced::{Alignment, Background, Border, Color, Element, Font, Length, Padding, Shadow};
use crate::core::entry::{Date, Entry};
use crate::core::i18n::{I18n, Language};
use crate::ui::design::icons;
use crate::ui::design::reticle::reticle;
use crate::ui::design::theme::ThemePalette;

pub fn days_in_month(year: i32, month: u32) -> u32 {
    let (ny, nm) = next_month(year, month);
    NaiveDate::from_ymd_opt(ny, nm, 1)
        .and_then(|d| d.pred_opt())
        .map(|d| d.day())
        .unwrap_or(30)
}

pub fn first_weekday_monday0(year: i32, month: u32) -> u32 {
    NaiveDate::from_ymd_opt(year, month, 1)
        .map(|d| d.weekday().num_days_from_monday())
        .unwrap_or(0)
}

pub fn prev_month(year: i32, month: u32) -> (i32, u32) {
    if month <= 1 {
        (year - 1, 12)
    } else {
        (year, month - 1)
    }
}

pub fn next_month(year: i32, month: u32) -> (i32, u32) {
    if month >= 12 {
        (year + 1, 1)
    } else {
        (year, month + 1)
    }
}

fn month_grid_core<'a, Message: Clone + 'a>(
    pal: &ThemePalette,
    lang: Language,
    ui_semibold: Font,
    mono_font: Font,
    year: i32,
    month: u32,
    selected_day: Option<(i32, u32, u32)>,
    entry_days: Option<&HashSet<u32>>,
    cell_height: f32,
    on_prev_month: Message,
    on_next_month: Message,
    on_select_day: impl Fn(i32, u32, u32) -> Message + Clone + 'a,
) -> Element<'a, Message> {
    let pal_prev = pal.clone();
    let pal_next = pal.clone();
    let today = Date::now();
    let today_tuple = (today.year as i32, today.month as u32, today.day as u32);

    let header = row![
        button(icons::icon(icons::CHEVRON_LEFT, 14.0, pal.txt_primary))
            .padding([5, 8])
            .style(move |_t, s| pal_prev.ghost_btn_style(s))
            .on_press(on_prev_month),
        container(
            row![
                text(I18n::month_name(month as u16, lang))
                    .size(13)
                    .font(ui_semibold)
                    .color(pal.txt_primary),
                text(format!("{year}"))
                    .size(12)
                    .font(mono_font)
                    .color(pal.txt_secondary),
            ]
            .spacing(6)
            .align_y(Alignment::Center),
        )
        .width(Length::Fill)
        .center_x(Length::Fill),
        button(icons::icon(icons::CHEVRON_RIGHT, 14.0, pal.txt_primary))
            .padding([5, 8])
            .style(move |_t, s| pal_next.ghost_btn_style(s))
            .on_press(on_next_month),
    ]
    .align_y(Alignment::Center)
    .spacing(4);

    let weekdays = I18n::weekdays_short(lang);
    let mut weekday_row = row![].spacing(3).width(Length::Fill);
    for wd in weekdays {
        weekday_row = weekday_row.push(
            container(
                text(wd)
                    .size(10)
                    .font(ui_semibold)
                    .color(pal.txt_secondary),
            )
            .width(Length::Fill)
            .center_x(Length::Fill)
            .padding([2, 0]),
        );
    }

    let offset = first_weekday_monday0(year, month);
    let total_days = days_in_month(year, month);
    let rows_needed = (offset + total_days).div_ceil(7).max(5);

    let mut grid = column![].spacing(3).width(Length::Fill);

    for r in 0..rows_needed {
        let mut week_row = row![].spacing(3).width(Length::Fill);
        for c in 0..7 {
            let slot = r * 7 + c;
            if slot < offset || slot >= offset + total_days {
                week_row = week_row.push(
                    Space::new()
                        .width(Length::Fill)
                        .height(Length::Fixed(cell_height)),
                );
                continue;
            }

            let day = slot - offset + 1;
            let is_selected = selected_day == Some((year, month, day));
            let is_today = today_tuple == (year, month, day);
            let has_entry = entry_days.is_some_and(|set| set.contains(&day));

            let txt_color = if is_selected {
                pal.txt_inverse
            } else if is_today {
                pal.accent_solid
            } else {
                pal.txt_primary
            };

            let dot_color = if is_selected {
                pal.txt_inverse
            } else {
                pal.accent_solid
            };

            let cell_body: Element<'a, Message> = if has_entry {
                column![
                    text(format!("{day}"))
                        .size(12)
                        .font(mono_font)
                        .color(txt_color),
                    container(Space::new().width(4).height(4))
                        .style(move |_| container::Style {
                            background: Some(Background::Color(dot_color)),
                            border: Border {
                                radius: Radius::new(2.0),
                                ..Border::default()
                            },
                            ..container::Style::default()
                        }),
                ]
                .spacing(1)
                .align_x(Alignment::Center)
                .into()
            } else {
                text(format!("{day}"))
                    .size(12)
                    .font(mono_font)
                    .color(txt_color)
                    .into()
            };

            let pal_cell = pal.clone();
            let msg = on_select_day(year, month, day);

            let btn = button(
                container(cell_body)
                    .width(Length::Fill)
                    .height(Length::Fill)
                    .center_x(Length::Fill)
                    .center_y(Length::Fill),
            )
            .width(Length::Fill)
            .height(Length::Fixed(cell_height))
            .padding(0)
            .style(move |_t, status| {
                if is_selected {
                    button::Style {
                        background: Some(Background::Gradient(pal_cell.accent_gradient)),
                        text_color: pal_cell.txt_inverse,
                        border: Border {
                            color: pal_cell.border_bevel,
                            width: 1.0,
                            radius: Radius::new(7.0),
                        },
                        shadow: Shadow::default(),
                        snap: true,
                    }
                } else if is_today {
                    button::Style {
                        background: Some(Background::Color(match status {
                            button::Status::Hovered => pal_cell.accent_soft,
                            _ => Color {
                                a: 0.12,
                                ..pal_cell.accent_solid
                            },
                        })),
                        text_color: pal_cell.accent_solid,
                        border: Border {
                            color: pal_cell.accent_solid,
                            width: 1.0,
                            radius: Radius::new(7.0),
                        },
                        shadow: Shadow::default(),
                        snap: true,
                    }
                } else {
                    let (bg, border_c) = match status {
                        button::Status::Hovered => {
                            (Background::Gradient(pal_cell.btn_base), pal_cell.border_main)
                        }
                        button::Status::Pressed => {
                            (Background::Gradient(pal_cell.btn_active), pal_cell.accent_solid)
                        }
                        _ => (Background::Color(Color::TRANSPARENT), Color::TRANSPARENT),
                    };
                    button::Style {
                        background: Some(bg),
                        text_color: pal_cell.txt_primary,
                        border: Border {
                            color: border_c,
                            width: 1.0,
                            radius: Radius::new(7.0),
                        },
                        shadow: Shadow::default(),
                        snap: true,
                    }
                }
            })
            .on_press(msg);

            week_row = week_row.push(btn);
        }
        grid = grid.push(week_row);
    }

    column![header, weekday_row, grid]
        .spacing(6)
        .width(Length::Fill)
        .into()
}

pub fn calendar_island<'a, Message: Clone + 'a>(
    pal: &ThemePalette,
    lang: Language,
    ui_font: Font,
    ui_semibold: Font,
    mono_font: Font,
    cal_year: i32,
    cal_month: u32,
    selected_day: Option<(i32, u32, u32)>,
    entries: &'a [Entry],
    on_prev_month: Message,
    on_next_month: Message,
    on_select_day: impl Fn(i32, u32, u32) -> Message + Clone + 'a,
    on_today: Message,
    on_show_all: Message,
) -> Element<'a, Message> {
    let entry_days: HashSet<u32> = entries
        .iter()
        .filter(|e| e.date.year as i32 == cal_year && e.date.month as u32 == cal_month)
        .map(|e| e.date.day as u32)
        .collect();

    let grid = month_grid_core(
        pal,
        lang,
        ui_semibold,
        mono_font,
        cal_year,
        cal_month,
        selected_day,
        Some(&entry_days),
        28.0,
        on_prev_month,
        on_next_month,
        on_select_day,
    );

    let pal_today = pal.clone();
    let pal_all = pal.clone();
    let pal_box = pal.clone();

    let footer = row![
        reticle(
            button(
                text(I18n::BtnToday.tr(lang))
                    .size(12)
                    .font(ui_font)
            )
            .width(Length::Fill)
            .padding([6, 10])
            .style(move |_t, s| pal_today.secondary_btn_style(s))
            .on_press(on_today),
            pal.accent_solid,
        ),
        reticle(
            button(
                text(I18n::BtnShowAll.tr(lang))
                    .size(12)
                    .font(ui_font)
            )
            .width(Length::Fill)
            .padding([6, 10])
            .style(move |_t, s| {
                if selected_day.is_none() {
                    pal_all.active_pill_btn_style(s)
                } else {
                    pal_all.secondary_btn_style(s)
                }
            })
            .on_press(on_show_all),
            pal.accent_solid,
        ),
    ]
    .spacing(6)
    .width(Length::Fill);

    container(column![grid, footer].spacing(8).width(Length::Fill))
        .width(Length::Fill)
        .padding(Padding::from([10, 10]))
        .style(move |_| pal_box.card_style(false))
        .into()
}

pub fn date_picker_dropdown<'a, Message: Clone + 'a>(
    pal: &ThemePalette,
    lang: Language,
    ui_font: Font,
    ui_semibold: Font,
    mono_font: Font,
    picker_year: i32,
    picker_month: u32,
    selected_date: (i32, u32, u32),
    on_prev_month: Message,
    on_next_month: Message,
    on_select_day: impl Fn(i32, u32, u32) -> Message + Clone + 'a,
    on_pick_today: Message,
) -> Element<'a, Message> {
    let grid = month_grid_core(
        pal,
        lang,
        ui_semibold,
        mono_font,
        picker_year,
        picker_month,
        Some(selected_date),
        None,
        29.0,
        on_prev_month,
        on_next_month,
        on_select_day,
    );

    let pal_today = pal.clone();
    let pal_box = pal.clone();

    let today_btn = reticle(
        button(
            container(
                text(I18n::BtnToday.tr(lang))
                    .size(12)
                    .font(ui_font),
            )
            .width(Length::Fill)
            .center_x(Length::Fill),
        )
        .width(Length::Fill)
        .padding([6, 10])
        .style(move |_t, s| pal_today.secondary_btn_style(s))
        .on_press(on_pick_today),
        pal.accent_solid,
    );

    container(column![grid, today_btn].spacing(8).width(Length::Fill))
        .width(Length::Fixed(276.0))
        .padding(12)
        .style(move |_| pal_box.island_alt_style())
        .into()
}
