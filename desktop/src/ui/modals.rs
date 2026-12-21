use std::fmt;
use iced::border::Radius;
use iced::gradient::{self, Gradient};
use iced::widget::{
    Space, button, column, container, mouse_area, pick_list, progress_bar, row, rule, scrollable,
    svg, text, text_input, toggler,
};
use iced::{Alignment, Background, Border, Color, Degrees, Element, Length, Padding, Shadow};
use uuid::Uuid;
use crate::core::i18n::{I18n, Language};
use crate::core::storage::SyncPeer;
use crate::core::stt::{AVAILABLE_MODELS, is_model_downloaded};
use crate::core::updater::AvailableUpdate;
use crate::ui::calendar::date_picker_dropdown;
use crate::ui::design::fonts::{FONT_LORA_REGULAR, FONT_LORA_SEMIBOLD};
use crate::ui::design::icons;
use crate::ui::design::reticle::reticle;
use crate::ui::design::theme::{SystemMode, ThemePalette};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PendingAction {
    SelectEntry(Uuid),
    NewEntry,
    CloseApp,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ConfirmDialog {
    DeleteEntry { id: Uuid, title: String },
    BatchDeleteEntries { ids: Vec<Uuid> },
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

pub(crate) fn backdrop_box<'a, Message: Clone + 'a>(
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
    on_close: Message,
    on_noop: Message,
    on_select_mode: fn(SystemMode) -> Message,
    on_open_import: Message,
    on_open_export: Message,
    on_open_sync: Message,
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
                    .font(FONT_LORA_SEMIBOLD)
                    .color(pal.txt_primary),
                text(format!("v{} • SQLite", env!("CARGO_PKG_VERSION")))
                    .size(11)
                    .font(FONT_LORA_REGULAR)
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

    let menu_item =
        |icon_bytes: &'static [u8], label: &'a str, msg: Message| -> Element<'a, Message> {
            let p = pal.clone();
            reticle(
                button(
                    row![
                        icons::icon(icon_bytes, 15.0, pal.accent_solid),
                        text(label)
                            .size(13)
                            .font(FONT_LORA_REGULAR)
                            .color(pal.txt_primary),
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
            menu_item(icons::IMPORT, I18n::BtnImport.tr(lang), on_open_import),
            menu_item(icons::EXPORT, I18n::BtnExport.tr(lang), on_open_export),
            menu_item(icons::SYNC, I18n::BtnSync.tr(lang), on_open_sync),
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
            left: 360.0,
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
    pub auto_save: bool,
    pub auto_save_delay_secs: u64,
    pub format_bar_always_visible: bool,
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
    pub on_select_language: fn(Language) -> Message,
    pub on_toggle_autosave: fn(bool) -> Message,
    pub on_toggle_format_bar_always_visible: fn(bool) -> Message,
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
                    .font(FONT_LORA_SEMIBOLD)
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
            .font(FONT_LORA_SEMIBOLD)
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

    // 2. Language
    let pal_pick = pal.clone();
    let pal_menu = pal.clone();
    let lang_row = row![
        text(I18n::LblLanguage.tr(lang))
            .size(13)
            .font(FONT_LORA_SEMIBOLD)
            .color(pal.txt_primary)
            .width(Length::Fill),
        pick_list(Language::ALL, Some(lang), actions.on_select_language)
            .font(FONT_LORA_REGULAR)
            .text_size(13)
            .padding([7, 12])
            .width(Length::Fixed(190.0))
            .style(move |_t, s| pal_pick.pick_list_style(s))
            .menu_style(move |_| pal_menu.menu_style()),
    ]
    .spacing(12)
    .align_y(Alignment::Center);

    // 3. Autosave & Interval
    let pal_tog = pal.clone();
    let pal_dec = pal.clone();
    let pal_inc = pal.clone();
    let autosave_row = row![
        text(I18n::LblAutoSave.tr(lang))
            .size(13)
            .font(FONT_LORA_SEMIBOLD)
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
            .font(FONT_LORA_REGULAR)
            .color(pal.txt_secondary)
            .width(Length::Fill),
        button(text("-").size(13).font(FONT_LORA_SEMIBOLD))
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
            .font(FONT_LORA_REGULAR)
            .color(pal.txt_primary),
        )
        .padding([4, 10]),
        button(text("+").size(13).font(FONT_LORA_SEMIBOLD))
            .padding([5, 11])
            .style(move |_t, s| pal_inc.secondary_btn_style(s))
            .on_press(actions.on_delay_inc),
    ]
    .spacing(8)
    .align_y(Alignment::Center);

    // 4. Whisper Offline Dictation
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
            .font(FONT_LORA_SEMIBOLD),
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
                .font(FONT_LORA_SEMIBOLD)
                .color(pal.txt_primary)
                .width(Length::Fill),
            text(model_status_txt)
                .size(11)
                .font(FONT_LORA_SEMIBOLD)
                .color(model_status_color),
        ]
        .align_y(Alignment::Center),
        row![
            pick_list(model_options, selected_model_opt, actions.on_select_model)
                .font(FONT_LORA_REGULAR)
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
                    .font(FONT_LORA_REGULAR)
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
                .font(FONT_LORA_REGULAR)
                .color(pal.txt_secondary)
                .width(Length::Fill),
            pick_list(stt_lang_options, selected_stt_lang, actions.on_select_stt_lang)
                .font(FONT_LORA_REGULAR)
                .text_size(13)
                .padding([7, 12])
                .width(Length::Fixed(190.0))
                .style(move |_t, s| pal_lpick.pick_list_style(s))
                .menu_style(move |_| pal_lmenu.menu_style()),
        ]
        .spacing(12)
        .align_y(Alignment::Center),
    );

    // 5. Storage Paths
    let path_box = |label: &'a str, val: &'a str| -> Element<'a, Message> {
        let pal_p = pal.clone();
        column![
            text(label)
                .size(12)
                .font(FONT_LORA_REGULAR)
                .color(pal.txt_secondary),
            container(
                text(val)
                    .size(12)
                    .font(FONT_LORA_REGULAR)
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

    let pal_dyn = pal.clone();
    let pal_alw = pal.clone();
    let always_vis = props.format_bar_always_visible;
    let format_bar_row = row![
        text(I18n::LblFormatBarMode.tr(lang))
            .size(13)
            .font(FONT_LORA_SEMIBOLD)
            .color(pal.txt_primary)
            .width(Length::Fill),
        button(text(I18n::OptFormatBarDynamic.tr(lang)).size(12).font(FONT_LORA_REGULAR))
            .padding([6, 10])
            .style(move |_t, s| {
                if !always_vis {
                    pal_dyn.primary_btn_style(s)
                } else {
                    pal_dyn.secondary_btn_style(s)
                }
            })
            .on_press((actions.on_toggle_format_bar_always_visible)(false)),
        button(text(I18n::OptFormatBarAlways.tr(lang)).size(12).font(FONT_LORA_REGULAR))
            .padding([6, 10])
            .style(move |_t, s| {
                if always_vis {
                    pal_alw.primary_btn_style(s)
                } else {
                    pal_alw.secondary_btn_style(s)
                }
            })
            .on_press((actions.on_toggle_format_bar_always_visible)(true)),
    ]
    .spacing(8)
    .align_y(Alignment::Center);

    let pal_scroll = pal.clone();
    let body = scrollable(
        column![
            theme_section,
            rule::horizontal(1).style({
                let p = pal.clone();
                move |_| p.rule_style()
            }),
            lang_row,
            autosave_row,
            interval_row,
            format_bar_row,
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
    .max_height(640.0)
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

pub struct AboutUpdateProps<'a> {
    pub checking: bool,
    pub available: Option<&'a AvailableUpdate>,
    pub downloading: bool,
    pub status_note: Option<&'a str>,
}

pub fn update_banner_island<'a, Message: Clone + 'a>(
    pal: &ThemePalette,
    lang: Language,
    update: &'a AvailableUpdate,
    downloading: bool,
    progress: Option<(u64, u64)>,
    on_install: Message,
    on_dismiss: Message,
) -> Element<'a, Message> {
    let pal_box = pal.clone();
    let pal_btn = pal.clone();
    let pal_dismiss = pal.clone();
    let pal_pb = pal.clone();

    let title_str = format!(
        "{}: v{}",
        I18n::MsgUpdateAvailable.tr(lang),
        update.latest_version
    );

    let mut content_row = row![
        icons::icon(icons::DOWNLOAD, 15.0, pal.accent_solid),
        text(title_str)
            .size(13)
            .font(FONT_LORA_SEMIBOLD)
            .color(pal.txt_primary),
    ]
    .spacing(10)
    .align_y(Alignment::Center);

    if downloading {
        let ratio = match progress {
            Some((done, total)) if total > 0 => (done as f32 / total as f32).clamp(0.0, 1.0),
            _ => 0.1,
        };
        let pct = (ratio * 100.0).round() as u32;
        content_row = content_row
            .push(Space::new().width(Length::Fill))
            .push(
                text(format!("{} ({pct}%)", I18n::MsgUpdateDownloading.tr(lang)))
                    .size(12)
                    .font(FONT_LORA_REGULAR)
                    .color(pal.txt_secondary),
            )
            .push(
                container(
                    progress_bar(0.0..=1.0, ratio)
                        .girth(8)
                        .style(move |_| pal_pb.progress_bar_style()),
                )
                .width(Length::Fixed(160.0)),
            );
    } else {
        if !update.notes.trim().is_empty() {
            let short_note: String = update
                .notes
                .lines()
                .next()
                .unwrap_or("")
                .chars()
                .take(72)
                .collect();
            content_row = content_row.push(
                text(short_note)
                    .size(12)
                    .font(FONT_LORA_REGULAR)
                    .color(pal.txt_secondary),
            );
        }

        let action_label = if update.asset.is_some() {
            I18n::BtnUpdateNow.tr(lang)
        } else {
            I18n::BtnOpenRelease.tr(lang)
        };

        content_row = content_row
            .push(Space::new().width(Length::Fill))
            .push(reticle(
                button(
                    text(action_label)
                        .size(12)
                        .font(FONT_LORA_SEMIBOLD),
                )
                .padding([6, 14])
                .style(move |_t, s| pal_btn.primary_btn_style(s))
                .on_press(on_install),
                pal.accent_solid,
            ))
            .push(
                button(
                    text(I18n::BtnLater.tr(lang))
                        .size(12)
                        .font(FONT_LORA_REGULAR),
                )
                .padding([6, 10])
                .style(move |_t, s| pal_dismiss.ghost_btn_style(s))
                .on_press(on_dismiss),
            );
    }

    container(content_row)
        .width(Length::Fill)
        .padding([8, 14])
        .style(move |_| {
            let mut s = pal_box.island_alt_style();
            s.border.color = pal_box.accent_solid;
            s
        })
        .into()
}

pub fn about_modal<'a, Message: Clone + 'a>(
    pal: &ThemePalette,
    lang: Language,
    update_props: AboutUpdateProps<'a>,
    on_check_updates: Message,
    on_install_update: Message,
    on_close: Message,
    on_noop: Message,
) -> Element<'a, Message> {
    let pal_card = pal.clone();
    let pal_close = pal.clone();
    let pal_badge = pal.clone();
    let pal_chk = pal.clone();
    let pal_upd = pal.clone();

    let mut check_btn = button(
        row![
            icons::icon(icons::DOWNLOAD, 14.0, pal.accent_solid),
            text(if update_props.checking {
                I18n::MsgUpdateChecking.tr(lang)
            } else {
                I18n::BtnCheckUpdates.tr(lang)
            })
            .size(12)
            .font(FONT_LORA_SEMIBOLD),
        ]
        .spacing(7)
        .align_y(Alignment::Center),
    )
    .padding([7, 12])
    .style(move |_t, s| pal_chk.secondary_btn_style(s));

    if !update_props.checking && !update_props.downloading {
        check_btn = check_btn.on_press(on_check_updates);
    }

    let mut update_row = row![reticle(check_btn, pal.accent_solid)]
        .spacing(8)
        .align_y(Alignment::Center);

    if let Some(avail) = update_props.available {
        let mut install_btn = button(
            text(if update_props.downloading {
                I18n::MsgUpdateDownloading.tr(lang).to_string()
            } else {
                format!("{} v{}", I18n::BtnUpdateNow.tr(lang), avail.latest_version)
            })
            .size(12)
            .font(FONT_LORA_SEMIBOLD),
        )
        .padding([7, 12])
        .style(move |_t, s| pal_upd.primary_btn_style(s));
        if !update_props.downloading {
            install_btn = install_btn.on_press(on_install_update);
        }
        update_row = update_row.push(reticle(install_btn, pal.accent_solid));
    } else if let Some(note) = update_props.status_note {
        update_row = update_row.push(
            text(note)
                .size(12)
                .font(FONT_LORA_REGULAR)
                .color(pal.txt_secondary),
        );
    }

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
                        .font(FONT_LORA_SEMIBOLD)
                        .color(pal.txt_primary),
                    text(format!(
                        "{}: v{}",
                        I18n::LblVersion.tr(lang),
                        env!("CARGO_PKG_VERSION")
                    ))
                    .size(12)
                    .font(FONT_LORA_REGULAR)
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
                .size(14)
                .font(FONT_LORA_REGULAR)
                .line_height(text::LineHeight::Relative(1.6))
                .color(pal.txt_primary),
            update_row,
            row![
                text(I18n::LblDeveloperRole.tr(lang))
                    .size(13)
                    .font(FONT_LORA_REGULAR)
                    .color(pal.txt_secondary),
                text("Nindor")
                    .size(13)
                    .font(FONT_LORA_SEMIBOLD)
                    .color(pal.accent_solid),
            ]
            .spacing(6),
            text(I18n::MsgCopyright.tr(lang))
                .size(11)
                .font(FONT_LORA_REGULAR)
                .color(pal.txt_secondary),
        ]
        .spacing(12),
    )
    .width(Length::Fixed(450.0))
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

pub struct SyncModalProps<'a> {
    pub pal: &'a ThemePalette,
    pub lang: Language,
    pub peers: &'a [SyncPeer],
    pub server_endpoint: Option<String>,
    pub qr_svg: Option<&'a str>,
    pub qr_uri: Option<&'a str>,
    pub qr_secs_left: u64,
    pub manual_uri: &'a str,
    pub busy: bool,
}

pub struct SyncModalActions<Message> {
    pub on_close: Message,
    pub on_noop: Message,
    pub on_show_qr: Message,
    pub on_close_qr: Message,
    pub on_sync_peer: fn(Uuid) -> Message,
    pub on_unpair_peer: fn(Uuid) -> Message,
    pub on_manual_uri_change: fn(String) -> Message,
    pub on_pair_manual: Message,
}

pub fn sync_modal<'a, Message: Clone + 'a>(
    props: SyncModalProps<'a>,
    actions: SyncModalActions<Message>,
) -> Element<'a, Message> {
    let pal = props.pal;
    let lang = props.lang;
    let pal_close = pal.clone();

    let header = row![
        icons::icon(icons::SYNC, 18.0, pal.accent_solid),
        text(I18n::LblSyncTitle.tr(lang))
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

    let mut content = column![].spacing(14).padding(Padding::from([4, 6]));

    if let Some(ep) = props.server_endpoint {
        let pal_ep = pal.clone();
        content = content.push(
            container(
                row![
                    text(I18n::LblLocalAddress.tr(lang))
                        .size(12)
                        .font(FONT_LORA_REGULAR)
                        .color(pal.txt_secondary),
                    Space::new().width(Length::Fill),
                    text(ep)
                        .size(12)
                        .font(FONT_LORA_SEMIBOLD)
                        .color(pal.accent_solid),
                ]
                .align_y(Alignment::Center),
            )
            .width(Length::Fill)
            .padding([8, 12])
            .style(move |_| pal_ep.card_style(false)),
        );
    }

    // 1. Paired devices section
    content = content.push(
        text(I18n::LblPairedDevices.tr(lang))
            .size(13)
            .font(FONT_LORA_SEMIBOLD)
            .color(pal.txt_secondary),
    );

    if props.peers.is_empty() {
        let pal_empty = pal.clone();
        content = content.push(
            container(
                text(I18n::MsgSyncStandalone.tr(lang))
                    .size(13)
                    .font(FONT_LORA_REGULAR)
                    .line_height(text::LineHeight::Relative(1.55))
                    .color(pal.txt_secondary),
            )
            .width(Length::Fill)
            .padding(12)
            .style(move |_| pal_empty.card_style(false)),
        );
    } else {
        for peer in props.peers {
            let pal_card = pal.clone();
            let pal_sync = pal.clone();
            let pal_unpair = pal.clone();
            let subtitle = match (&peer.last_endpoint, peer.last_synced_at) {
                (Some(ep), Some(ts)) => format!("{ep} • {}", ts.format_human(lang)),
                (Some(ep), None) => format!("{ep} • {}", I18n::LblNeverSynced.tr(lang)),
                (None, Some(ts)) => ts.format_human(lang),
                (None, None) => I18n::LblNeverSynced.tr(lang).to_string(),
            };
            let has_dial_endpoint = peer
                .last_endpoint
                .as_deref()
                .map(|ep| ep.contains(':'))
                .unwrap_or(false);

            let mut row_btns = row![
                column![
                    text(&peer.device_name)
                        .size(14)
                        .font(FONT_LORA_SEMIBOLD)
                        .color(pal.txt_primary),
                    text(subtitle)
                        .size(11)
                        .font(FONT_LORA_REGULAR)
                        .color(pal.txt_secondary),
                ]
                .spacing(2)
                .width(Length::Fill),
            ]
            .spacing(8)
            .align_y(Alignment::Center);

            if has_dial_endpoint {
                let mut sync_btn = button(
                    row![
                        icons::icon(icons::SYNC, 13.0, pal.txt_inverse),
                        text(I18n::BtnSyncNow.tr(lang))
                            .size(12)
                            .font(FONT_LORA_SEMIBOLD),
                    ]
                    .spacing(6)
                    .align_y(Alignment::Center),
                )
                .padding([6, 12])
                .style(move |_t, s| pal_sync.primary_btn_style(s));

                if !props.busy {
                    sync_btn = sync_btn.on_press((actions.on_sync_peer)(peer.peer_id));
                }
                row_btns = row_btns.push(reticle(sync_btn, pal.accent_solid));
            }

            let mut unpair_btn = button(
                text(I18n::BtnUnpair.tr(lang))
                    .size(12)
                    .font(FONT_LORA_REGULAR),
            )
            .padding([6, 10])
            .style(move |_t, s| pal_unpair.danger_ghost_btn_style(s));
            if !props.busy {
                unpair_btn = unpair_btn.on_press((actions.on_unpair_peer)(peer.peer_id));
            }
            row_btns = row_btns.push(unpair_btn);

            content = content.push(
                container(row_btns)
                    .width(Length::Fill)
                    .padding([10, 12])
                    .style(move |_| pal_card.card_style(false)),
            );
        }
        content = content.push(
            text(I18n::LblAutoSyncHint.tr(lang))
                .size(11)
                .font(FONT_LORA_REGULAR)
                .color(pal.txt_secondary),
        );
    }

    content = content.push(rule::horizontal(1).style({
        let p = pal.clone();
        move |_| p.rule_style()
    }));

    // 2. QR Code Pairing section
    if let (Some(qr_svg), Some(qr_uri)) = (props.qr_svg, props.qr_uri) {
        let pal_close_qr = pal.clone();
        let pal_uri = pal.clone();
        let qr_handle = svg::Handle::from_memory(qr_svg.as_bytes().to_vec());

        let qr_box = container(
            svg(qr_handle)
                .width(Length::Fixed(210.0))
                .height(Length::Fixed(210.0)),
        )
        .padding(10)
        .style(|_| container::Style {
            background: Some(Background::Color(Color::WHITE)),
            border: Border {
                color: Color::from_rgba(0.0, 0.0, 0.0, 0.12),
                width: 1.0,
                radius: Radius::new(12.0),
            },
            ..container::Style::default()
        });

        content = content.push(
            column![
                text(I18n::MsgSyncQrHint.tr(lang))
                    .size(13)
                    .font(FONT_LORA_REGULAR)
                    .line_height(text::LineHeight::Relative(1.5))
                    .color(pal.txt_primary),
                container(qr_box).width(Length::Fill).center_x(Length::Fill),
                row![
                    text(format!("{}s", props.qr_secs_left))
                        .size(12)
                        .font(FONT_LORA_SEMIBOLD)
                        .color(pal.accent_solid),
                    Space::new().width(Length::Fill),
                    button(
                        text(I18n::BtnCloseQr.tr(lang))
                            .size(12)
                            .font(FONT_LORA_REGULAR),
                    )
                    .padding([6, 12])
                    .style(move |_t, s| pal_close_qr.secondary_btn_style(s))
                    .on_press(actions.on_close_qr),
                ]
                .align_y(Alignment::Center),
                text_input("", qr_uri)
                    .font(FONT_LORA_REGULAR)
                    .size(11)
                    .padding([7, 10])
                    .width(Length::Fill)
                    .style(move |_t, s| pal_uri.input_style(s)),
                text(I18n::LblFirewallHint.tr(lang))
                    .size(11)
                    .font(FONT_LORA_REGULAR)
                    .line_height(text::LineHeight::Relative(1.45))
                    .color(pal.txt_secondary),
            ]
            .spacing(10),
        );
    } else {
        let pal_qr = pal.clone();
        let mut qr_btn = button(
            row![
                icons::icon(icons::QR, 15.0, pal.txt_inverse),
                text(I18n::BtnShowQr.tr(lang))
                    .size(13)
                    .font(FONT_LORA_SEMIBOLD),
            ]
            .spacing(8)
            .align_y(Alignment::Center),
        )
        .padding([8, 16])
        .style(move |_t, s| pal_qr.primary_btn_style(s));
        if !props.busy {
            qr_btn = qr_btn.on_press(actions.on_show_qr);
        }
        content = content.push(reticle(qr_btn, pal.accent_solid));
    }

    content = content.push(rule::horizontal(1).style({
        let p = pal.clone();
        move |_| p.rule_style()
    }));

    // 3. Manual pairing (PC <-> PC or fallback)
    let pal_in = pal.clone();
    let pal_pair = pal.clone();
    let mut pair_btn = button(
        text(I18n::BtnPairByCode.tr(lang))
            .size(12)
            .font(FONT_LORA_SEMIBOLD),
    )
    .padding([8, 14])
    .style(move |_t, s| pal_pair.secondary_btn_style(s));
    if !props.busy && !props.manual_uri.trim().is_empty() {
        pair_btn = pair_btn.on_press(actions.on_pair_manual);
    }

    content = content.push(
        column![
            text(I18n::LblManualPair.tr(lang))
                .size(12)
                .font(FONT_LORA_REGULAR)
                .color(pal.txt_secondary),
            row![
                text_input(I18n::PlaceholderPairUri.tr(lang), props.manual_uri)
                    .on_input(actions.on_manual_uri_change)
                    .font(FONT_LORA_REGULAR)
                    .size(12)
                    .padding([8, 10])
                    .width(Length::Fill)
                    .style(move |_t, s| pal_in.input_style(s)),
                reticle(pair_btn, pal.accent_solid),
            ]
            .spacing(8)
            .align_y(Alignment::Center),
        ]
        .spacing(6),
    );

    let pal_scroll = pal.clone();
    let body = scrollable(content)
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
    .width(Length::Fixed(560.0))
    .max_height(660.0)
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

pub fn confirm_modal<'a, Message: Clone + 'a>(
    pal: &ThemePalette,
    lang: Language,
    dialog: &ConfirmDialog,
    on_cancel: Message,
    on_noop: Message,
    on_confirm_delete: fn(Uuid) -> Message,
    on_confirm_batch_delete: fn(Vec<Uuid>) -> Message,
    on_save_and_proceed: fn(PendingAction) -> Message,
    on_discard_and_proceed: fn(PendingAction) -> Message,
) -> Element<'a, Message> {
    let pal_card = pal.clone();
    let pal_cancel = pal.clone();

    let (title, body, buttons_row): (&'static str, String, Element<'a, Message>) = match dialog {
        ConfirmDialog::DeleteEntry { id, title } => {
            let pal_del = pal.clone();
            let btns = row![
                Space::new().width(Length::Fill),
                button(
                    text(I18n::BtnCancel.tr(lang))
                        .size(13)
                        .font(FONT_LORA_REGULAR)
                )
                .padding([7, 14])
                .style(move |_t, s| pal_cancel.secondary_btn_style(s))
                .on_press(on_cancel.clone()),
                button(
                    text(I18n::BtnConfirmDelete.tr(lang))
                        .size(13)
                        .font(FONT_LORA_SEMIBOLD)
                )
                .padding([7, 14])
                .style(move |_t, s| pal_del.danger_btn_style(s))
                .on_press(on_confirm_delete(*id)),
            ]
            .spacing(8)
            .align_y(Alignment::Center);

            (
                I18n::MsgDeleteConfirmTitle.tr(lang),
                format!("{} ({})", I18n::MsgDeleteConfirmBody.tr(lang), title),
                btns.into(),
            )
        }
        ConfirmDialog::BatchDeleteEntries { ids } => {
            let pal_del = pal.clone();
            let count = ids.len();
            let btns = row![
                Space::new().width(Length::Fill),
                button(
                    text(I18n::BtnCancel.tr(lang))
                        .size(13)
                        .font(FONT_LORA_REGULAR)
                )
                .padding([7, 14])
                .style(move |_t, s| pal_cancel.secondary_btn_style(s))
                .on_press(on_cancel.clone()),
                button(
                    text(format!("{} ({count})", I18n::BtnConfirmDelete.tr(lang)))
                        .size(13)
                        .font(FONT_LORA_SEMIBOLD)
                )
                .padding([7, 14])
                .style(move |_t, s| pal_del.danger_btn_style(s))
                .on_press(on_confirm_batch_delete(ids.clone())),
            ]
            .spacing(8)
            .align_y(Alignment::Center);

            (
                I18n::MsgDeleteConfirmTitle.tr(lang),
                format!("{} ({count})", I18n::MsgDeleteConfirmBody.tr(lang)),
                btns.into(),
            )
        }
        ConfirmDialog::UnsavedChanges(pending) => {
            let pal_disc = pal.clone();
            let pal_save = pal.clone();
            let btns = row![
                Space::new().width(Length::Fill),
                button(
                    text(I18n::BtnCancel.tr(lang))
                        .size(13)
                        .font(FONT_LORA_REGULAR)
                )
                .padding([7, 12])
                .style(move |_t, s| pal_cancel.secondary_btn_style(s))
                .on_press(on_cancel.clone()),
                button(
                    text(I18n::BtnDiscard.tr(lang))
                        .size(13)
                        .font(FONT_LORA_REGULAR)
                )
                .padding([7, 12])
                .style(move |_t, s| pal_disc.danger_ghost_btn_style(s))
                .on_press(on_discard_and_proceed(pending.clone())),
                reticle(
                    button(
                        text(I18n::BtnSave.tr(lang))
                            .size(13)
                            .font(FONT_LORA_SEMIBOLD)
                    )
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
                .font(FONT_LORA_SEMIBOLD)
                .color(pal.txt_primary),
            text(body)
                .size(14)
                .font(FONT_LORA_REGULAR)
                .line_height(text::LineHeight::Relative(1.5))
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
                .font(FONT_LORA_SEMIBOLD)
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
