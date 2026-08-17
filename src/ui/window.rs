use chrono::Local;
use dioxus::desktop::{window, Config, LogicalSize, WindowBuilder, tao::window::Icon};
use dioxus::prelude::*;
use image::ImageFormat;
use crate::ui::color::{SystemMode, ThemeSlot};
use crate::core::configuration::ExConfig;
use crate::core::entry::Entry;
use crate::core::journal::Journal;
use crate::core::i18n::*;
use tokio::time::sleep;
use std::time::Duration;
use crate::core::data::*;
use base64::{engine::general_purpose::STANDARD, Engine as _};


pub const BTN_ADD: &[u8] = include_bytes!("../data/assets/Button_Add.png");
pub const BTN_CANCEL: &[u8] = include_bytes!("../data/assets/Cancel_Button.png");
pub const BTN_DELETE: &[u8] = include_bytes!("../data/assets/Delete_Button.png");
pub const BTN_EDIT: &[u8] = include_bytes!("../data/assets/Edit_Button.png");
pub const ICON_JOURNAL: &[u8] = include_bytes!("../data/assets/Journal_Icon.png");
pub const ICON_PROFILE: &[u8] = include_bytes!("../data/assets/Profile_Icon.png");
pub const BTN_SAVE: &[u8] = include_bytes!("../data/assets/Save_Button.png");
pub const ICON_SEARCH: &[u8] = include_bytes!("../data/assets/Search_Icon.png");


/// Перетворює вшиті байти у формат Data URI, який розуміє тег <img src="...">
pub fn b64_img(bytes: &[u8]) -> String {
    format!("data:image/png;base64,{}", STANDARD.encode(bytes))
}


fn load_window_icon() -> Icon {
    let image_bytes = include_bytes!("../data/assets/Journal_Icon.png");

    let image = image::load_from_memory_with_format(image_bytes, ImageFormat::Png)
        .expect("Failed to load window icon")
        .into_rgba8();

    let (width, height) = image.dimensions();
    let rgba = image.into_raw();

    // Створюємо об'єкт іконки для операційної системи
    Icon::from_rgba(rgba, width, height).expect("Failed to build window icon")
}


pub struct ExWindow {
    width: u32,
    height: u32,
    title: String,
}

impl ExWindow {
    pub fn new() -> Self {
        Self {
            title: "Щоденник".to_string(),
            width: 1400,
            height: 800,
        }
    }

    pub fn run(&self) {
        let mut conf = ExConfig::load();

        // Визначення змінних під кольори
        let bg_base        = ThemeSlot::BackgroundBase.as_css_style(&conf.theme);
        let bg_surface     = ThemeSlot::BackgroundSurface.as_css_style(&conf.theme);
        let bg_element     = ThemeSlot::BackgroundElement.as_css_style(&conf.theme);
        let btn_bg_base    = ThemeSlot::ButtonBackgroundBase.as_css_style(&conf.theme);
        let btn_bg_active  = ThemeSlot::ButtonBackgroundActive.as_css_style(&conf.theme);
        let btn_bg_hover   = ThemeSlot::ButtonBackgroundHover.as_css_style(&conf.theme);
        let border_subtle  = ThemeSlot::BorderSubtle.as_css_style(&conf.theme);
        let border_main    = ThemeSlot::BorderMain.as_css_style(&conf.theme);
        let border_bevel   = ThemeSlot::BorderBevel.as_css_style(&conf.theme);
        let txt_primary    = ThemeSlot::TextPrimary.as_css_style(&conf.theme);
        let txt_secondary  = ThemeSlot::TextSecondary.as_css_style(&conf.theme);
        let txt_inverse    = ThemeSlot::TextInverse.as_css_style(&conf.theme);
        let status_success = ThemeSlot::StatusSuccess.as_css_style(&conf.theme);
        let status_warning = ThemeSlot::StatusWarning.as_css_style(&conf.theme);
        let status_error   = ThemeSlot::StatusError.as_css_style(&conf.theme);

        let window_setup = WindowBuilder::new()
            .with_title(self.title.clone())
            .with_inner_size(LogicalSize::new(self.width, self.height))
            .with_resizable(true)
            .with_decorations(false)
            .with_transparent(true)
            .with_window_icon(Some(load_window_icon()));

        let head_styles = format!(r#"
            <style>
                body, html {{
                    margin: 0;
                    padding: 0;
                    height: 100vh;
                    overflow: hidden;
                    font-family: system-ui, sans-serif;
                }}
            </style>

            <style>
                :root {{
                    --bg-base: {bg_base};
                    --bg-surface: {bg_surface};
                    --bg-element: {bg_element};
                    --btn-bg-base: {btn_bg_base};
                    --btn-bg-active: {btn_bg_active};
                    --btn-bg-hover: {btn_bg_hover};
                    --border-subtle: {border_subtle};
                    --border-main: {border_main};
                    --border-bevel: {border_bevel};
                    --txt-primary: {txt_primary};
                    --txt-secondary: {txt_secondary};
                    --txt-inverse: {txt_inverse};
                    --status-success: {status_success};
                    --status-warning: {status_warning};
                    --status_error: {status_error};
                }}
            </style>

            <style>{}</style>
            <style>{}</style>
        "#,
                                  include_str!("styles/window.css"),
                                  include_str!("styles/layout.css"));

        let config = Config::new()
            .with_window(window_setup)
            .with_custom_head(head_styles);

        LaunchBuilder::desktop().with_cfg(config).launch(WindowLayout);
    }
}

#[component]
fn WindowHead() -> Element {
    let mut is_window_maximized = use_signal(|| false);
    let mut is_profile_opened = use_signal(|| false);
    let mut is_config_opened = use_signal(|| false);
    let mut is_about_opened = use_signal(|| false);
    let title = window().title();

    rsx! {
        div {
            class: "head",

            button {
                class: "button-profile hoverable",
                onclick: move |_| is_profile_opened.toggle(),

                img {
                    class: "compact-img",
                    src: b64_img(ICON_PROFILE),
                    alt: "Profile"
                }
            }

            div {
                class: "drag-zone",
                onmousedown: |_| { window().drag(); },
                cursor: "default",

                span {
                    class: "title-and-icon",
                    span {
                        class: "title-text",
                        "{title}"
                    }

                    img {
                        class: "compact-img",
                        src: b64_img(ICON_JOURNAL),
                        alt: "Diary"
                    }
                }
            }

            div {
                class: "controller-buttons-container",

                button {
                    class: "window-control-button hoverable",
                    onclick: |_| { window().set_minimized(true); },
                    "▁"
                }

                button {
                    class: "window-control-button hoverable",
                    onclick: move |_| {
                        let state = !is_window_maximized();
                        window().set_maximized(state);
                        is_window_maximized.set(state);
                    },
                    "▢"
                }

                button {
                    class: "window-control-button hoverable",
                    onclick: |_| { window().close(); },
                    "✖"
                }
            }

            if is_profile_opened() {
                Profile { is_config_opened: is_config_opened, is_about_opened: is_about_opened }
            }

            if is_config_opened() {
                Configuration { is_config_opened: is_config_opened }
            }

            if is_about_opened() {
                AboutWindow { is_about_opened: is_about_opened }
            }
        }
    }
}

#[component]
fn WindowLayout() -> Element {
    let mut journal = use_context_provider(|| Signal::new(Journal::load()));
    let mut selected_id = use_signal(|| None::<u64>);
    let mut search_query = use_signal(String::new);
    let mut edit_mode = use_signal(|| false);
    let mut is_expanded = use_signal(|| false);
    let conf = use_context_provider(|| Signal::new(ExConfig::load()));

    // Фонова задача для автозбереження
    use_coroutine(move |_: UnboundedReceiver<()>| async move {
        loop {
            // Засинаємо на 60 секунд (інтервал автозбереження)
            sleep(Duration::from_secs(conf.read().auto_save_sec)).await;

            // Прокидаємось, перевіряємо налаштування і зберігаємо
            if conf.read().autosave {
                journal.read().save();
            }
        }
    });


    let filtered_entries = use_memo(move || {
        let query = search_query().to_lowercase();

        let mut entries: Vec<_> = journal
            .read()
            .entries
            .iter()
            .filter(|e| {
                query.is_empty()
                    || e.title.to_lowercase().contains(&query)
                    || e.content.to_lowercase().contains(&query)
            })
            .cloned()
            .collect();

        entries.sort_by(|a, b| b.date.cmp(&a.date)); // Сортування від найновіших до найстаріших
        entries
    });

    rsx! {
        div {
            class: "window",

            {WindowHead()}

            div {
                class: "main-layout",

                div {
                    class: "header-layout",


                    button {
                        class: "control-button-add-entry hoverable",
                        onclick: move |_| {
                            let id = journal.write().add_entry(
                                format!("{}", Local::now().format("%-Y-%-m-%-d %H:%M")),
                                String::new()
                            );
                            selected_id.set(Some(id));
                            edit_mode.set(true);
                        },

                        img {
                            class: "compact-img",
                            src: b64_img(BTN_ADD),
                            alt: "Add Entry"
                        }

                        span {
                            class: "primary-text",
                            {I18n::BtnAddEntry.tr(conf.read().language)}
                        }

                    }

                    div {
                        class: if is_expanded() { "search-container expanded" } else { "search-container" },

                        label {
                            class: "search-icon-btn",
                            "for": "main-search-input",
                            onclick: move |_| is_expanded.toggle(),

                            img {
                                class: "compact-img",
                                src: b64_img(ICON_SEARCH),
                                alt: "Search"
                            }
                        },

                        input {
                            id: "main-search-input",
                            class: "search-field",
                            placeholder: {I18n::PlaceholderSearch.tr(conf.read().language)},
                            value: "{search_query}",
                            oninput: move |evt| search_query.set(evt.value()),
                            onkeydown: move |evt| {
                                if evt.key() == Key::Escape {
                                    is_expanded.set(false);
                                }
                            },
                            onfocusout: move |_| is_expanded.set(false)
                        }
                    }
                }

                div {
                    class: "body-layout",

                    div {
                        class: "sidebar",

                        h2 {
                            class: "sidebar-title",
                            {I18n::SidebarTitle.tr(conf.read().language)}
                        }

                        for entry in filtered_entries() {
                            EntryCard {
                                key: "{entry.id}",
                                entry: entry.clone(),
                                selected: selected_id() == Some(entry.id),
                                onclick: move |_| {
                                    selected_id.set(Some(entry.id));
                                    edit_mode.set(false);
                                }
                            }
                        }

                        if filtered_entries().is_empty() {
                            div {
                                class: "filtered_empty",
                                if search_query().is_empty() {
                                    {I18n::MsgNoEntries.tr(conf.read().language)}
                                } else {
                                    {I18n::MsgNotFound.tr(conf.read().language)}
                                }
                            }
                        }
                    }

                    div {
                        class: "work-region",

                        if let Some(id) = selected_id() {
                            if let Some(entry) = journal.read().entries.iter().find(|e| e.id == id) {
                                EntryEditor {
                                    key: "{entry.id}",
                                    entry: entry.clone(),
                                    edit_mode: edit_mode(),
                                    on_save: move |(title, content): (String, String)| {
                                        journal.write().update_entry(id, title, content);
                                        edit_mode.set(false);
                                        journal.read().save();
                                    },
                                    on_delete: move |_| {
                                        journal.write().remove_entry(id);
                                        selected_id.set(None);
                                        edit_mode.set(false);
                                        journal.read().save();
                                    },
                                    on_update: move |_| edit_mode.set(true),
                                    on_cancel: move |_| edit_mode.set(false)
                                }
                            }
                        } else {
                            div {
                                class: "work-region-text",
                                {I18n::MsgSelectOrCreate.tr(conf.read().language)}
                            }
                        }
                    }
                }
            }
        }
    }
}

#[component]
fn EntryCard(entry: Entry, selected: bool, onclick: EventHandler<()>) -> Element {
    let entry_content = entry.content.lines().next().unwrap_or("");
    let card_class = if selected { "entry_card selected" } else { "entry_card" };

    rsx! {
        div {
            class: "{card_class} hoverable",
            onclick: move |_| onclick.call(()),

            div {
                class: "entry_title",
                "{entry.title}"
            }

            if entry.title != entry.date.get_date() {

                div {
                    class: "entry_date",
                    "{entry.date.get_date()}"
                }

            }

            if !entry.content.is_empty() {
                div {
                    class: "entry_content_empty",
                    "{entry_content}"
                }
            }
        }
    }
}

#[component]
fn EntryEditor(
    entry: Entry,
    edit_mode: bool,
    on_save: EventHandler<(String, String)>,
    on_delete: EventHandler<()>,
    on_update: EventHandler<()>,
    on_cancel: EventHandler<()>
) -> Element {
    let mut title = use_signal(|| entry.title.clone());
    let mut content = use_signal(|| entry.content.clone());
    let mut is_expanded = use_signal(|| false);
    let conf = use_context::<Signal<ExConfig>>();


    // Оновлення сигналів при зміні вибраного запису через key або стріми
    use_effect(use_reactive((&entry.title, &entry.content), move |(t, c)| {
        title.set(t);
        content.set(c);
    }));

    rsx! {
        div {
            class: "entry_editor",

            div {
                class: "toolbar",

                div {
                    class: "toolbar-buttons",

                    if edit_mode {
                        button {
                            class: "control-button hoverable",
                            onclick: move |_| on_save.call((title(), content())),

                            img {
                                class: "control-button-img",
                                src: b64_img(BTN_SAVE),
                                alt: I18n::AltSaveEntry.tr(conf.read().language)
                            }
                        }

                        button {
                            class: "control-button hoverable",
                            onclick: move |_| on_cancel.call(()),

                            img {
                                class: "control-button-img",
                                src: b64_img(BTN_CANCEL),
                                alt: I18n::AltCancel.tr(conf.read().language)
                            }
                        }
                    } else {
                        button {
                            class: "control-button hoverable",
                            onclick: move |_| on_update.call(()),

                            img {
                                class: "control-button-img",
                                src: b64_img(BTN_EDIT),
                                alt: I18n::AltEditEntry.tr(conf.read().language)
                            }
                        }

                        button {
                            class: "control-button hoverable",
                            onclick: move |_| on_delete.call(()),

                            img {
                                class: "control-button-img",
                                src: b64_img(BTN_DELETE),
                                alt: I18n::AltDeleteEntry.tr(conf.read().language)
                            }
                        }
                    }
                }
            }

            div {
                class: "editor-content",

                if edit_mode {
                    input {
                        class: "editor-title-input",
                        value: "{title}",
                        placeholder: I18n::PlaceholderTitle.tr(conf.read().language),
                        oninput: move |evt| title.set(evt.value())
                    }

                    textarea {
                        class: "editor-content-input",
                        value: "{content}",
                        placeholder: I18n::PlaceholderContent.tr(conf.read().language),
                        oninput: move |evt| content.set(evt.value())
                    }
                } else {
                    h1 {
                        class: "entry-title-display",
                        "{entry.title}"
                    }

                    div {
                        class: "entry-content",
                        "{entry.content}"
                    }

                    if entry.content.is_empty() {
                        div {
                            class: "entry-content-empty",
                            {I18n::MsgEntryEmpty.tr(conf.read().language)}
                        }
                    }
                }
            }
        }
    }
}


#[component]
fn Profile(is_config_opened: Signal<bool>, is_about_opened: Signal<bool>) -> Element {
    let conf = use_context::<Signal<ExConfig>>();
    let mut journal = use_context::<Signal<Journal>>();

    rsx! {
        div {
            class: "profile-popup",

            button {
                class: "profile-button hoverable",
                onclick: move |_| {
                    is_config_opened.toggle()
                },
                img {},
                {I18n::BtnSettings.tr(conf.read().language)}
            }

            button {
                class: "profile-button hoverable",
                onclick: move |_| {
                    if let Some(imported) = DataManager::import_entries(conf.read().language) {
                        let mut j = journal();
                        let mut added = false;

                        for new_entry in imported {
                            let is_duplicate = j.entries.iter().any(|existing| {
                                existing.date == new_entry.date && existing.content == new_entry.content
                            });

                            if !is_duplicate {
                                j.entries.push(new_entry);
                                added = true;
                            }
                        }

                        if added {
                            j.entries.sort_by(|a, b| b.date.cmp(&a.date));
                            j.save();
                            journal.set(j);
                        }
                    }
                },
                img {},
                {I18n::BtnImport.tr(conf.read().language)}
            }

            button {
                class: "profile-button hoverable",
                onclick: move |_| {
                    DataManager::export_entries(&journal.read().entries, conf.read().language);
                },
                img {},
                {I18n::BtnExport.tr(conf.read().language)}
            }

            button {
                class: "profile-button hoverable",
                onclick: move |_| {
                    is_about_opened.toggle()
                },
                img {},
                {I18n::BtnAbout.tr(conf.read().language)}
            }
        }
    }
}


#[component]
fn Configuration(is_config_opened: Signal<bool>) -> Element {
    let conf = use_context::<Signal<ExConfig>>();

    let mut local_conf = use_signal(|| conf());
    let mut needs_restart = use_signal(|| false);

    let current_conf = local_conf();

    rsx! {
        div {
            class: "settings-overlay",
            onclick: move |_| is_config_opened.set(false),

            div {
                class: "settings-modal",
                onclick: move |evt| evt.stop_propagation(),

                div {
                    class: "settings-header",
                    h2 { "{I18n::BtnSettings.tr(current_conf.language)}" }
                    button {
                        class: "close-btn",
                        onclick: move |_| is_config_opened.set(false),
                        "✕"
                    }
                }

                div {
                    class: "setting-row",
                    div {
                        class: "setting-info",
                        span { class: "setting-label", {I18n::LblTheme.tr(current_conf.language)}}
                    }
                    select {
                        class: "control-input",
                        value: match current_conf.theme {
                            SystemMode::Day => "Day",
                            SystemMode::Night => "Night",
                            SystemMode::Morning => "Morning",
                            SystemMode::Evening => "Evening",
                        },
                        onchange: move |evt| {
                            let mut updated = local_conf();
                            updated.theme = match evt.value().as_str() {
                                "Day" => SystemMode::Day,
                                "Morning" => SystemMode::Morning,
                                "Evening" => SystemMode::Evening,
                                _ => SystemMode::Night,
                            };
                            updated.save();
                            local_conf.set(updated);
                            needs_restart.set(true);
                        },
                        option { value: "Day", {I18n::OptThemeDay.tr(current_conf.language)} }
                        option { value: "Night", {I18n::OptThemeNight.tr(current_conf.language)} }
                        option { value: "Morning", {I18n::OptThemeMorning.tr(current_conf.language)} }
                        option { value: "Evening", {I18n::OptThemeEvening.tr(current_conf.language)} }
                    }
                }

                div {
                    class: "setting-row",
                    div {
                        class: "setting-info",
                        span { class: "setting-label", {I18n::LblLanguage.tr(current_conf.language)} }
                    }
                    select {
                        class: "control-input",
                        value: match current_conf.language {
                            Language::Uk => "Uk",
                            Language::En => "En",
                            Language::Pl => "Pl",
                        },
                        onchange: move |evt| {
                            let mut updated = local_conf();
                            updated.language = match evt.value().as_str() {
                                "En" => Language::En,
                                "Pl" => Language::Pl,
                                _ => Language::Uk,
                            };
                            updated.save();
                            local_conf.set(updated);
                            needs_restart.set(true);
                        },
                        option { value: "Uk", "Українська" }

                        option { value: "En", "English" }

                        option { value: "Pl", "Polski" }
                    }
                }

                div {
                    class: "setting-row",
                    div {
                        class: "setting-info",
                        span { class: "setting-label", {I18n::LblAutoSave.tr(current_conf.language)} }
                    }
                    label {
                        class: "toggle",
                        input {
                            r#type: "checkbox",
                            checked: current_conf.autosave,
                            onchange: move |evt| {
                                let mut updated = local_conf();
                                updated.autosave = evt.value() == "true";
                                if updated.autosave && updated.auto_save_sec == 0 {
                                    updated.auto_save_sec = 60;
                                }
                                updated.save();
                                local_conf.set(updated);
                                needs_restart.set(true);
                            }
                        }
                        span { class: "slider" }
                    }
                }

                div {
                    class: "setting-row",
                    div {
                        class: "setting-info",
                        span { class: "setting-label", {I18n::LblInterval.tr(current_conf.language)} }
                        span { class: "setting-sublabel", {I18n::LblSeconds.tr(current_conf.language)} }
                    }
                    input {
                        r#type: "number",
                        class: "control-input",
                        disabled: !current_conf.autosave,
                        min: "5",
                        value: "{current_conf.auto_save_sec}",
                        oninput: move |evt| {
                            if let Ok(sec) = evt.value().parse::<u64>() {
                                let mut updated = local_conf();
                                updated.auto_save_sec = sec;
                                updated.save();
                                local_conf.set(updated);
                                needs_restart.set(true);
                            }
                        }
                    }
                }

                div {
                    style: "margin-top: 32px;",
                    div {
                        class: "setting-info",
                        style: "margin-bottom: 8px;",
                        span { class: "setting-label", {I18n::LblConfigPath.tr(current_conf.language)} }
                    }
                    div {
                        class: "path-display",
                        "{current_conf.config_path}"
                    }
                }

                if needs_restart() {
                    div {
                        class: "restart-notice",
                        {I18n::MsgRestartRequired.tr(current_conf.language)}
                    }
                }
            }
        }
    }
}

#[component]
pub fn AboutWindow(is_about_opened: Signal<bool>) -> Element {
    let conf = use_context::<Signal<ExConfig>>();
    let current_conf = conf();

    rsx! {
        div {
            class: "settings-overlay",
            onclick: move |_| is_about_opened.set(false),

            div {
                class: "settings-modal",
                onclick: move |evt| evt.stop_propagation(),

                div {
                    class: "settings-header",
                    h2 { "{I18n::BtnAbout.tr(current_conf.language)}" }
                    button {
                        class: "close-btn",
                        onclick: move |_| is_about_opened.set(false),
                        "✕"
                    }
                }

                div {
                    class: "about-content",
                    style: "display: flex; flex-direction: column; align-items: center; padding: 24px 0; color: var(--txt-primary);",

                    img {
                        src: b64_img(ICON_JOURNAL),
                        style: "width: 80px; height: 80px; margin-bottom: 16px; border-radius: 50%; border: 2px solid var(--border-main);"
                    }

                    h1 { style: "margin-bottom: 8px; font-size: 1.5rem;", "{I18n::AppTitle.tr(current_conf.language)}" }
                    p { style: "color: var(--txt-secondary); margin-bottom: 24px; font-size: 0.9rem;", "{I18n::LblVersion.tr(current_conf.language)} 0.8.0" }

                    div {
                        style: "background: var(--bg-surface); width: 100%; padding: 16px; border-radius: 8px; border: 1px solid var(--border-level); margin-bottom: 24px;",
                        p {
                            style: "margin-bottom: 12px; line-height: 1.5;",
                            "{I18n::MsgAboutDescription.tr(current_conf.language)}"
                        }
                        div {
                            style: "display: flex; justify-content: space-between; border-top: 1px solid var(--border-main); padding-top: 12px; font-size: 0.9rem;",
                            span { style: "color: var(--txt-secondary);", "{I18n::LblDeveloperRole.tr(current_conf.language)}" }
                            span { style: "font-weight: bold;", "Nindor" }
                        }
                    }

                    p {
                        style: "color: var(--txt-secondary); font-size: 0.8rem; text-align: center;",
                        "{I18n::MsgCopyright.tr(current_conf.language)}"
                    }
                }
            }
        }
    }
}