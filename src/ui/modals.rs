use std::fmt;
use iced::border::Radius;
use iced::gradient::{self, Gradient};
use iced::widget::{
    Space, button, column, container, mouse_area, pick_list, progress_bar, rule, scrollable, text,
    toggler, row,
};
use iced::{Alignment, Background, Border, Color, Degrees, Element, Font, Length, Padding, Shadow};
use crate::core::i18n::{I18n, Language};
use crate::core::stt::{AVAILABLE_MODELS, is_model_downloaded};
use crate::ui::calendar::date_picker_dropdown;
use crate::ui::design::fonts::FontChoice;
use crate::ui::design::icons;
use crate::ui::design::reticle::reticle;
use crate::ui::design::theme::{SystemMode, ThemePalette};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PendingAction {
    SelectEntry(u64),
    NewEntry,
    CloseApp,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ConfirmDialog {
    DeleteEntry { id: u64, title: String },
    UnsavedChanges(PendingAction),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ModelOption {
    pub filename: &'static str,
    pub display: String,
}

impl fmt::Display for ModelOption {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.display)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SttLangOption {
    pub code: &'static str,
    pub display: String,
}

impl fmt::Display for SttLangOption {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.display)
    }
}

fn gradient_from_stops(angle_deg: f32, stops: &[(f32, Color)]) -> Gradient {
    let mut g = gradient::Linear::new(Degrees(angle_deg));
    for &(offset, color) in stops {
        g = g.add_stop(offset, color);
    }
    Gradient::Linear(g)
}

fn theme_label(mode: SystemMode, lang: Language) -> &'static str {
    match mode {
        SystemMode::Morning => I18n::OptThemeMorning.tr(lang),
        SystemMode::Day => I18n::OptThemeDay.tr(lang),
        SystemMode::Evening => I18n::OptThemeEvening.tr(lang),
        SystemMode::Night => I18n::OptThemeNight.tr(lang),
    }
}

fn backdrop_box<'a, Message: Clone + 'a>(
    dim: bool,
    is_dark: bool,
    padding: Padding,
    center: bool,
    card: Element<'a, Message>,
    on_close: Message,
    on_noop: Message,
) -> Element<'a, Message> {
    let shield = mouse_area(card).on_press(on_noop);
    let bg_color = if dim {
        Color::from_rgba(0.0, 0.0, 0.0, if is_dark { 0.56 } else { 0.34 })
    } else {
        Color::TRANSPARENT
    };

    let mut wrapper = container(shield)
        .width(Length::Fill)
        .height(Length::Fill)
        .padding(padding)
        .style(move |_| container::Style {
            background: Some(Background::Color(bg_color)),
            ..container::Style::default()
        });

    if center {
        wrapper = wrapper.center_x(Length::Fill).center_y(Length::Fill);
    }

    mouse_area(wrapper).on_press(on_close).into()
}

pub fn app_menu_overlay<'a, Message: Clone + 'a>(
    pal: &ThemePalette,
    current_mode: SystemMode,
    lang: Language,
    ui_font: Font,
    ui_semibold: Font,
    mono_font: Font,
    on_close: Message,
    on_noop: Message,
    on_select_mode: fn(SystemMode) -> Message,
    on_import: Message,
    on_export: Message,
    on_open_settings: Message,
    on_open_about: Message,
) -> Element<'a, Message> {
    let pal_card = pal.clone();
    let pal_badge = pal.clone();

    let menu_header = container(
        row![
            container(icons::icon(icons::JOURNAL_MARK, 18.0, pal.accent_solid))
                .padding(8)
                .style({
                    let p = pal.clone();
                    move |_| container::Style {
                        background: Some(Background::Color(p.accent_soft)),
                        border: Border {
                            color: p.accent_solid,
                            width: 1.0,
                            radius: Radius::new(10.0),
                        },
                        ..container::Style::default()
                    }
                }),
            column![
                text(I18n::AppTitle.tr(lang))
                    .size(14)
                    .font(ui_semibold)
                    .color(pal.txt_primary),
                text(format!("v{} • SQLite", env!("CARGO_PKG_VERSION")))
                    .size(11)
                    .font(mono_font)
                    .color(pal.txt_secondary),
            ]
            .spacing(2),
        ]
        .spacing(10)
        .align_y(Alignment::Center),
    )
    .width(Length::Fill)
    .padding(10)
    .style(move |_| pal_badge.card_style(false));

    let mut swatch_row = row![].spacing(6).width(Length::Fill);
    for &mode in SystemMode::ALL {
        let m_pal = mode.palette();
        let selected = mode == current_mode;
        let grad = gradient_from_stops(135.0, &m_pal.canvas_stops);
        let swatch = container(
            container(Space::new().width(10).height(10)).style({
                let accent = m_pal.accent_solid;
                move |_| container::Style {
                    background: Some(Background::Color(accent)),
                    border: Border {
                        radius: Radius::new(5.0),
                        ..Border::default()
                    },
                    ..container::Style::default()
                }
            }),
        )
        .center_x(Length::Fill)
        .center_y(Length::Fixed(24.0))
        .style(move |_| container::Style {
            background: Some(Background::Gradient(grad)),
            border: Border {
                color: if selected {
                    m_pal.accent_solid
                } else {
                    m_pal.border_main
                },
                width: if selected { 2.0 } else { 1.0 },
                radius: Radius::new(7.0),
            },
            ..container::Style::default()
        });

        swatch_row = swatch_row.push(
            button(swatch)
                .padding(0)
                .width(Length::Fill)
                .style(|_, _| button::Style {
                    background: None,
                    border: Border::default(),
                    shadow: Shadow::default(),
                    text_color: Color::WHITE,
                    snap: true,
                })
                .on_press(on_select_mode(mode)),
        );
    }

    let menu_item = |icon_bytes: &'static [u8], label: &'a str, msg: Message| -> Element<'a, Message> {
        let p = pal.clone();
        reticle(
            button(
                row![
                    icons::icon(icon_bytes, 15.0, pal.accent_solid),
                    text(label).size(13).font(ui_font).color(pal.txt_primary),
                ]
                .spacing(10)
                .align_y(Alignment::Center),
            )
            .width(Length::Fill)
            .padding([8, 10])
            .style(move |_t, s| p.ghost_btn_style(s))
            .on_press(msg),
            pal.accent_solid,
        )
    };

    let card = container(
        column![
            menu_header,
            swatch_row,
            rule::horizontal(1).style({
                let p = pal.clone();
                move |_| p.rule_style()
            }),
            menu_item(icons::IMPORT, I18n::BtnImport.tr(lang), on_import),
            menu_item(icons::EXPORT, I18n::BtnExport.tr(lang), on_export),
            menu_item(icons::SETTINGS, I18n::BtnSettings.tr(lang), on_open_settings),
            menu_item(icons::INFO, I18n::BtnAbout.tr(lang), on_open_about),
        ]
        .spacing(8)
        .width(Length::Fill),
    )
    .width(Length::Fixed(268.0))
    .padding(12)
    .style(move |_| pal_card.island_alt_style());

    backdrop_box(
        false,
        pal.is_dark,
        Padding {
            top: 56.0,
            left: 10.0,
            right: 0.0,
            bottom: 0.0,
        },
        false,
        card.into(),
        on_close,
        on_noop,
    )
}

pub fn date_picker_overlay<'a, Message: Clone + 'a>(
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
    on_close: Message,
    on_noop: Message,
) -> Element<'a, Message> {
    let dropdown = date_picker_dropdown(
        pal,
        lang,
        ui_font,
        ui_semibold,
        mono_font,
        picker_year,
        picker_month,
        selected_date,
        on_prev_month,
        on_next_month,
        on_select_day,
        on_pick_today,
    );

    backdrop_box(
        false,
        pal.is_dark,
        Padding {
            top: 158.0,
            left: 336.0,
            right: 0.0,
            bottom: 0.0,
        },
        false,
        dropdown,
        on_close,
        on_noop,
    )
}

pub struct SettingsViewProps<'a> {
    pub pal: &'a ThemePalette,
    pub mode: SystemMode,
    pub lang: Language,
    pub font_choice: FontChoice,
    pub ui_font: Font,
    pub ui_semibold: Font,
    pub mono_font: Font,
    pub auto_save: bool,
    pub auto_save_delay_secs: u64,
    pub stt_model: &'a str,
    pub stt_language: &'a str,
    pub downloading_model: Option<&'a str>,
    pub download_progress: Option<(u64, u64)>,
    pub db_path: &'a str,
    pub config_path: &'a str,
}

pub struct SettingsActions<Message> {
    pub on_close: Message,
    pub on_noop: Message,
    pub on_select_mode: fn(SystemMode) -> Message,
    pub on_select_font: fn(FontChoice) -> Message,
    pub on_select_language: fn(Language) -> Message,
    pub on_toggle_autosave: fn(bool) -> Message,
    pub on_delay_dec: Message,
    pub on_delay_inc: Message,
    pub on_select_model: fn(ModelOption) -> Message,
    pub on_download_model: Message,
    pub on_select_stt_lang: fn(SttLangOption) -> Message,
}

pub fn settings_modal<'a, Message: Clone + 'a>(
    props: SettingsViewProps<'a>,
    actions: SettingsActions<Message>,
) -> Element<'a, Message> {
    let pal = props.pal;
    let lang = props.lang;

    let pal_close = pal.clone();
    let header = row![
        icons::icon(icons::SETTINGS, 18.0, pal.accent_solid),
        text(I18n::BtnSettings.tr(lang))
            .size(17)
            .font(props.ui_semibold)
            .color(pal.txt_primary),
        Space::new().width(Length::Fill),
        button(icons::icon(icons::CLOSE, 14.0, pal.txt_secondary))
            .padding([6, 8])
            .style(move |_t, s| pal_close.ghost_btn_style(s))
            .on_press(actions.on_close.clone()),
    ]
    .spacing(10)
    .align_y(Alignment::Center);

    // 1. Theme Cards (2x2)
    let make_theme_card = |m: SystemMode| -> Element<'a, Message> {
        let m_pal = m.palette();
        let selected = props.mode == m;
        let grad = gradient_from_stops(135.0, &m_pal.canvas_stops);
        let swatch = container(
            row![
                container(Space::new().width(14).height(14)).style({
                    let accent = m_pal.accent_solid;
                    let bevel = m_pal.border_bevel;
                    move |_| container::Style {
                        background: Some(Background::Color(accent)),
                        border: Border {
                            color: bevel,
                            width: 1.0,
                            radius: Radius::new(7.0),
                        },
                        ..container::Style::default()
                    }
                }),
                Space::new().width(Length::Fill),
                text(theme_label(m, lang))
                    .size(13)
                    .font(props.ui_semibold)
                    .color(m_pal.txt_primary),
            ]
            .align_y(Alignment::Center)
            .padding([0, 12]),
        )
        .width(Length::Fill)
        .center_y(Length::Fixed(46.0))
        .style(move |_| container::Style {
            background: Some(Background::Gradient(grad)),
            border: Border {
                color: if selected {
                    m_pal.accent_solid
                } else {
                    m_pal.border_main
                },
                width: if selected { 2.0 } else { 1.0 },
                radius: Radius::new(10.0),
            },
            ..container::Style::default()
        });

        reticle(
            button(swatch)
                .width(Length::Fill)
                .padding(0)
                .style(|_, _| button::Style {
                    background: None,
                    border: Border::default(),
                    shadow: Shadow::default(),
                    text_color: Color::WHITE,
                    snap: true,
                })
                .on_press((actions.on_select_mode)(m)),
            m_pal.accent_solid,
        )
    };

    let theme_section = column![
        text(I18n::LblTheme.tr(lang))
            .size(13)
            .font(props.ui_semibold)
            .color(pal.txt_secondary),
        row![
            make_theme_card(SystemMode::Morning),
            make_theme_card(SystemMode::Day),
        ]
        .spacing(10)
        .width(Length::Fill),
        row![
            make_theme_card(SystemMode::Evening),
            make_theme_card(SystemMode::Night),
        ]
        .spacing(10)
        .width(Length::Fill),
    ]
    .spacing(8);

    // 2. Typography Selector (Jura / Fira Code)
    let make_font_card = |fc: FontChoice| -> Element<'a, Message> {
        let selected = props.font_choice == fc;
        let pal_f = pal.clone();
        let name = match fc {
            FontChoice::Jura => I18n::OptFontJura.tr(lang),
            FontChoice::FiraCode => I18n::OptFontFiraCode.tr(lang),
        };
        let preview_font = fc.regular();
        let card = container(
            column![
                text(name)
                    .size(13)
                    .font(fc.semibold())
                    .color(if selected {
                        pal.accent_solid
                    } else {
                        pal.txt_primary
                    }),
                text("Aa Бб 0123 — :: =>")
                    .size(12)
                    .font(preview_font)
                    .color(pal.txt_secondary),
            ]
            .spacing(3),
        )
        .width(Length::Fill)
        .padding([8, 12])
        .style(move |_| pal_f.card_style(selected));

        reticle(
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
                .on_press((actions.on_select_font)(fc)),
            pal.accent_solid,
        )
    };

    let font_section = column![
        text(I18n::LblFont.tr(lang))
            .size(13)
            .font(props.ui_semibold)
            .color(pal.txt_secondary),
        row![
            make_font_card(FontChoice::Jura),
            make_font_card(FontChoice::FiraCode),
        ]
        .spacing(10)
        .width(Length::Fill),
    ]
    .spacing(8);

    // 3. Language
    let pal_pick = pal.clone();
    let pal_menu = pal.clone();
    let lang_row = row![
        text(I18n::LblLanguage.tr(lang))
            .size(13)
            .font(props.ui_semibold)
            .color(pal.txt_primary)
            .width(Length::Fill),
        pick_list(Language::ALL, Some(lang), actions.on_select_language)
            .font(props.ui_font)
            .text_size(13)
            .padding([7, 12])
            .width(Length::Fixed(190.0))
            .style(move |_t, s| pal_pick.pick_list_style(s))
            .menu_style(move |_| pal_menu.menu_style()),
    ]
    .spacing(12)
    .align_y(Alignment::Center);

    // 4. Autosave & Interval
    let pal_tog = pal.clone();
    let pal_dec = pal.clone();
    let pal_inc = pal.clone();
    let autosave_row = row![
        text(I18n::LblAutoSave.tr(lang))
            .size(13)
            .font(props.ui_semibold)
            .color(pal.txt_primary)
            .width(Length::Fill),
        toggler(props.auto_save)
            .on_toggle(actions.on_toggle_autosave)
            .style(move |_t, s| pal_tog.toggler_style(s)),
    ]
    .spacing(12)
    .align_y(Alignment::Center);

    let interval_row = row![
        text(I18n::LblInterval.tr(lang))
            .size(13)
            .font(props.ui_font)
            .color(pal.txt_secondary)
            .width(Length::Fill),
        button(text("-").size(13).font(props.mono_font))
            .padding([5, 11])
            .style(move |_t, s| pal_dec.secondary_btn_style(s))
            .on_press(actions.on_delay_dec),
        container(
            text(format!(
                "{} {}",
                props.auto_save_delay_secs,
                I18n::LblSeconds.tr(lang)
            ))
            .size(13)
            .font(props.mono_font)
            .color(pal.txt_primary),
        )
        .padding([4, 10]),
        button(text("+").size(13).font(props.mono_font))
            .padding([5, 11])
            .style(move |_t, s| pal_inc.secondary_btn_style(s))
            .on_press(actions.on_delay_inc),
    ]
    .spacing(8)
    .align_y(Alignment::Center);

    // 5. Whisper STT
    let model_options: Vec<ModelOption> = AVAILABLE_MODELS
        .iter()
        .map(|m| ModelOption {
            filename: m.filename,
            display: format!("{} ({})", m.label, m.size_label),
        })
        .collect();
    let selected_model_opt = model_options
        .iter()
        .find(|o| o.filename == props.stt_model)
        .cloned();
    let is_downloaded = is_model_downloaded(props.stt_model);
    let is_downloading = props.downloading_model.is_some();

    let pal_mpick = pal.clone();
    let pal_mmenu = pal.clone();
    let pal_dl = pal.clone();
    let pal_pb = pal.clone();

    let model_status_color = if is_downloaded {
        pal.status_success
    } else {
        pal.status_warning
    };
    let model_status_txt = if is_downloaded {
        I18n::MsgModelReady.tr(lang)
    } else {
        I18n::MsgModelMissing.tr(lang)
    };

    let mut dl_btn = button(
        row![
            icons::icon(icons::DOWNLOAD, 14.0, pal.txt_inverse),
            text(if is_downloading {
                I18n::MsgModelDownloading.tr(lang)
            } else {
                I18n::BtnDownloadModel.tr(lang)
            })
            .size(12)
            .font(props.ui_semibold),
        ]
        .spacing(7)
        .align_y(Alignment::Center),
    )
    .padding([7, 14])
    .style(move |_t, s| pal_dl.primary_btn_style(s));

    if !is_downloading {
        dl_btn = dl_btn.on_press(actions.on_download_model);
    }

    let stt_lang_options = vec![
        SttLangOption {
            code: "auto",
            display: I18n::OptSttAuto.tr(lang).to_string(),
        },
        SttLangOption {
            code: "uk",
            display: "Українська".to_string(),
        },
        SttLangOption {
            code: "en",
            display: "English".to_string(),
        },
        SttLangOption {
            code: "pl",
            display: "Polski".to_string(),
        },
    ];
    let selected_stt_lang = stt_lang_options
        .iter()
        .find(|o| o.code == props.stt_language)
        .cloned()
        .or_else(|| stt_lang_options.first().cloned());

    let pal_lpick = pal.clone();
    let pal_lmenu = pal.clone();

    let mut whisper_section = column![
        row![
            text(I18n::LblWhisperModel.tr(lang))
                .size(13)
                .font(props.ui_semibold)
                .color(pal.txt_primary)
                .width(Length::Fill),
            text(model_status_txt)
                .size(11)
                .font(props.ui_semibold)
                .color(model_status_color),
        ]
        .align_y(Alignment::Center),
        row![
            pick_list(model_options, selected_model_opt, actions.on_select_model)
                .font(props.ui_font)
                .text_size(12)
                .padding([7, 10])
                .width(Length::Fill)
                .style(move |_t, s| pal_mpick.pick_list_style(s))
                .menu_style(move |_| pal_mmenu.menu_style()),
            reticle(dl_btn, pal.accent_solid),
        ]
        .spacing(8)
        .align_y(Alignment::Center),
    ]
    .spacing(8);

    if is_downloading {
        let ratio = match props.download_progress {
            Some((done, total)) if total > 0 => (done as f32 / total as f32).clamp(0.0, 1.0),
            _ => 0.08,
        };
        let pct = (ratio * 100.0).round() as u32;
        whisper_section = whisper_section.push(
            row![
                progress_bar(0.0..=1.0, ratio)
                    .girth(8)
                    .style(move |_| pal_pb.progress_bar_style()),
                text(format!("{pct}%"))
                    .size(11)
                    .font(props.mono_font)
                    .color(pal.txt_secondary),
            ]
            .spacing(8)
            .align_y(Alignment::Center),
        );
    }

    whisper_section = whisper_section.push(
        row![
            text(I18n::LblSttLanguage.tr(lang))
                .size(13)
                .font(props.ui_font)
                .color(pal.txt_secondary)
                .width(Length::Fill),
            pick_list(stt_lang_options, selected_stt_lang, actions.on_select_stt_lang)
                .font(props.ui_font)
                .text_size(13)
                .padding([7, 12])
                .width(Length::Fixed(190.0))
                .style(move |_t, s| pal_lpick.pick_list_style(s))
                .menu_style(move |_| pal_lmenu.menu_style()),
        ]
        .spacing(12)
        .align_y(Alignment::Center),
    );

    // 6. Paths
    let path_box = |label: &'a str, val: &'a str| -> Element<'a, Message> {
        let pal_p = pal.clone();
        column![
            text(label)
                .size(12)
                .font(props.ui_font)
                .color(pal.txt_secondary),
            container(
                text(val)
                    .size(11)
                    .font(props.mono_font)
                    .color(pal.txt_primary),
            )
            .width(Length::Fill)
            .padding([8, 10])
            .style(move |_| container::Style {
                background: Some(Background::Color(pal_p.bg_input)),
                border: Border {
                    color: pal_p.border_subtle,
                    width: 1.0,
                    radius: Radius::new(8.0),
                },
                ..container::Style::default()
            }),
        ]
        .spacing(4)
        .into()
    };

    let pal_scroll = pal.clone();
    let body = scrollable(
        column![
            theme_section,
            rule::horizontal(1).style({
                let p = pal.clone();
                move |_| p.rule_style()
            }),
            font_section,
            rule::horizontal(1).style({
                let p = pal.clone();
                move |_| p.rule_style()
            }),
            lang_row,
            autosave_row,
            interval_row,
            rule::horizontal(1).style({
                let p = pal.clone();
                move |_| p.rule_style()
            }),
            whisper_section,
            rule::horizontal(1).style({
                let p = pal.clone();
                move |_| p.rule_style()
            }),
            path_box(I18n::LblDatabasePath.tr(lang), props.db_path),
            path_box(I18n::LblConfigPath.tr(lang), props.config_path),
        ]
        .spacing(14)
        .padding(Padding::from([4, 6])),
    )
    .direction(scrollable::Direction::Vertical(
        scrollable::Scrollbar::new().width(6).scroller_width(5),
    ))
    .spacing(6)
    .style(move |_t, s| pal_scroll.scrollable_style(s));

    let pal_modal = pal.clone();
    let card = container(
        column![
            header,
            rule::horizontal(1).style({
                let p = pal.clone();
                move |_| p.rule_style()
            }),
            body,
        ]
        .spacing(12)
        .height(Length::Fill),
    )
    .width(Length::Fixed(580.0))
    .max_height(650.0)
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

pub fn about_modal<'a, Message: Clone + 'a>(
    pal: &ThemePalette,
    lang: Language,
    ui_font: Font,
    ui_semibold: Font,
    mono_font: Font,
    on_close: Message,
    on_noop: Message,
) -> Element<'a, Message> {
    let pal_card = pal.clone();
    let pal_close = pal.clone();
    let pal_badge = pal.clone();

    let card = container(
        column![
            row![
                container(icons::icon(icons::JOURNAL_MARK, 24.0, pal.accent_solid))
                    .padding(10)
                    .style(move |_| container::Style {
                        background: Some(Background::Color(pal_badge.accent_soft)),
                        border: Border {
                            color: pal_badge.accent_solid,
                            width: 1.0,
                            radius: Radius::new(12.0),
                        },
                        ..container::Style::default()
                    }),
                column![
                    text(I18n::AppTitle.tr(lang))
                        .size(19)
                        .font(ui_semibold)
                        .color(pal.txt_primary),
                    text(format!(
                        "{}: v{}",
                        I18n::LblVersion.tr(lang),
                        env!("CARGO_PKG_VERSION")
                    ))
                    .size(12)
                    .font(mono_font)
                    .color(pal.accent_solid),
                ]
                .spacing(2)
                .width(Length::Fill),
                button(icons::icon(icons::CLOSE, 14.0, pal.txt_secondary))
                    .padding([6, 8])
                    .style(move |_t, s| pal_close.ghost_btn_style(s))
                    .on_press(on_close.clone()),
            ]
            .spacing(12)
            .align_y(Alignment::Center),
            rule::horizontal(1).style({
                let p = pal.clone();
                move |_| p.rule_style()
            }),
            text(I18n::MsgAboutDescription.tr(lang))
                .size(13)
                .font(ui_font)
                .color(pal.txt_primary),
            row![
                text(I18n::LblDeveloperRole.tr(lang))
                    .size(12)
                    .font(ui_font)
                    .color(pal.txt_secondary),
                text("Nindor")
                    .size(12)
                    .font(mono_font)
                    .color(pal.accent_solid),
            ]
            .spacing(6),
            text(I18n::MsgCopyright.tr(lang))
                .size(11)
                .font(mono_font)
                .color(pal.txt_secondary),
        ]
        .spacing(12),
    )
    .width(Length::Fixed(430.0))
    .padding(18)
    .style(move |_| pal_card.island_alt_style());

    backdrop_box(
        true,
        pal.is_dark,
        Padding::ZERO,
        true,
        card.into(),
        on_close,
        on_noop,
    )
}

pub fn confirm_modal<'a, Message: Clone + 'a>(
    pal: &ThemePalette,
    lang: Language,
    ui_font: Font,
    ui_semibold: Font,
    dialog: &ConfirmDialog,
    on_cancel: Message,
    on_noop: Message,
    on_confirm_delete: fn(u64) -> Message,
    on_save_and_proceed: fn(PendingAction) -> Message,
    on_discard_and_proceed: fn(PendingAction) -> Message,
) -> Element<'a, Message> {
    let pal_card = pal.clone();
    let pal_cancel = pal.clone();

    let (title, body, buttons_row): (&'static str, String, Element<'a, Message>) = match dialog {
        ConfirmDialog::DeleteEntry { id, title } => {
            let entry_label = title.as_str();
            let pal_del = pal.clone();
            let btns = row![
                Space::new().width(Length::Fill),
                button(text(I18n::BtnCancel.tr(lang)).size(13).font(ui_font))
                    .padding([7, 14])
                    .style(move |_t, s| pal_cancel.secondary_btn_style(s))
                    .on_press(on_cancel.clone()),
                button(
                    text(I18n::BtnConfirmDelete.tr(lang))
                        .size(13)
                        .font(ui_semibold)
                )
                .padding([7, 14])
                .style(move |_t, s| pal_del.danger_btn_style(s))
                .on_press(on_confirm_delete(*id)),
            ]
            .spacing(8)
            .align_y(Alignment::Center);

            (
                I18n::MsgDeleteConfirmTitle.tr(lang),
                format!("{} ({})", I18n::MsgDeleteConfirmBody.tr(lang), entry_label),
                btns.into(),
            )
        }
        ConfirmDialog::UnsavedChanges(pending) => {
            let pal_disc = pal.clone();
            let pal_save = pal.clone();
            let btns = row![
                Space::new().width(Length::Fill),
                button(text(I18n::BtnCancel.tr(lang)).size(13).font(ui_font))
                    .padding([7, 12])
                    .style(move |_t, s| pal_cancel.secondary_btn_style(s))
                    .on_press(on_cancel.clone()),
                button(text(I18n::BtnDiscard.tr(lang)).size(13).font(ui_font))
                    .padding([7, 12])
                    .style(move |_t, s| pal_disc.danger_ghost_btn_style(s))
                    .on_press(on_discard_and_proceed(pending.clone())),
                reticle(
                    button(text(I18n::BtnSave.tr(lang)).size(13).font(ui_semibold))
                        .padding([7, 14])
                        .style(move |_t, s| pal_save.primary_btn_style(s))
                        .on_press(on_save_and_proceed(pending.clone())),
                    pal.accent_solid,
                ),
            ]
            .spacing(8)
            .align_y(Alignment::Center);

            (
                I18n::MsgUnsavedTitle.tr(lang),
                I18n::MsgUnsavedBody.tr(lang).to_string(),
                btns.into(),
            )
        }
    };

    let card = container(
        column![
            text(title)
                .size(16)
                .font(ui_semibold)
                .color(pal.txt_primary),
            text(body)
                .size(13)
                .font(ui_font)
                .color(pal.txt_secondary),
            buttons_row,
        ]
        .spacing(14),
    )
    .width(Length::Fixed(420.0))
    .padding(18)
    .style(move |_| pal_card.island_alt_style());

    backdrop_box(
        true,
        pal.is_dark,
        Padding::ZERO,
        true,
        card.into(),
        on_cancel,
        on_noop,
    )
}

pub fn toast_banner<'a, Message: Clone + 'a>(
    pal: &ThemePalette,
    message: &'a str,
    is_error: bool,
    ui_semibold: Font,
) -> Element<'a, Message> {
    let accent = if is_error {
        pal.status_error
    } else {
        pal.status_success
    };
    let pal_box = pal.clone();

    let badge = container(
        row![
            icons::icon(if is_error { icons::INFO } else { icons::CHECK }, 15.0, accent),
            text(message)
                .size(13)
                .font(ui_semibold)
                .color(pal.txt_primary),
        ]
        .spacing(8)
        .align_y(Alignment::Center),
    )
    .padding([10, 16])
    .style(move |_| {
        let mut s = pal_box.island_alt_style();
        s.border.color = accent;
        s
    });

    container(badge)
        .width(Length::Fill)
        .height(Length::Fill)
        .align_x(iced::alignment::Horizontal::Right)
        .align_y(iced::alignment::Vertical::Bottom)
        .padding(Padding {
            top: 0.0,
            left: 0.0,
            right: 22.0,
            bottom: 22.0,
        })
        .into()
}
