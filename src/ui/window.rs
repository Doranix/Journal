use chrono::Local;
use dioxus::desktop::{window, Config, LogicalSize, WindowBuilder, tao::window::Icon};
use dioxus::desktop::tao::event::DeviceEvent::Button;
use dioxus::prelude::*;
use image::ImageFormat;
use crate::ui::color::{SystemMode, ThemeSlot};
use crate::core::configuration::ExConfig;
use crate::core::entry::Entry;
use crate::core::journal::Journal;
use crate::core::i18n::*;
use tokio::time::sleep;
use std::time::Duration;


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

        conf.theme = SystemMode::Evening;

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
    let title = window().title();

    rsx! {
        div {
            class: "head",

            button {
                class: "button-profile hoverable",
                onclick: move |_| is_profile_opened.toggle(),

                img {
                    class: "compact-img",
                    src: asset!("../data/assets/Profile_Icon.png"),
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
                        src: asset!("../data/assets/Journal_Icon.png"),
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
                Profile { is_config_opened: is_config_opened }
            }

            if is_config_opened() {
                Configuration {}
            }
        }
    }
}

#[component]
fn WindowLayout() -> Element {
    let mut journal = use_signal(Journal::load);
    let mut selected_id = use_signal(|| None::<u64>);
    let mut search_query = use_signal(String::new);
    let mut edit_mode = use_signal(|| false);
    let mut is_expanded = use_signal(|| false);
    let conf = ExConfig::load();

    // Фонова задача для автозбереження
    use_coroutine(move |_: UnboundedReceiver<()>| async move {
        loop {
            // Засинаємо на 60 секунд (інтервал автозбереження)
            sleep(Duration::from_secs(conf.auto_save_sec)).await;

            // Прокидаємось, перевіряємо налаштування і зберігаємо
            if conf.autosave {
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
                            src: asset!("../data/assets/Button_Add.png"),
                            alt: "Add Entry"
                        }

                        span {
                            class: "primary-text",
                            {I18n::BtnAddEntry.tr(conf.language)}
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
                                src: asset!("../data/assets/Search_Icon.png"),
                                alt: "Search"
                            }
                        },

                        input {
                            id: "main-search-input",
                            class: "search-field",
                            placeholder: {I18n::PlaceholderSearch.tr(conf.language)},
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
                            {I18n::SidebarTitle.tr(conf.language)}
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
                                    {I18n::MsgNoEntries.tr(conf.language)}
                                } else {
                                    {I18n::MsgNotFound.tr(conf.language)}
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
                                {I18n::MsgSelectOrCreate.tr(conf.language)}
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
    let conf = ExConfig::load();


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
                                src: asset!("../data/assets/Save_Button.png"),
                                alt: {I18n::AltSaveEntry.tr(conf.language)}
                            }
                        }

                        button {
                            class: "control-button hoverable",
                            onclick: move |_| on_cancel.call(()),

                            img {
                                class: "control-button-img",
                                src: asset!("../data/assets/Cancel_Button.png"),
                                alt: {I18n::AltCancel.tr(conf.language)}
                            }
                        }
                    } else {
                        button {
                            class: "control-button hoverable",
                            onclick: move |_| on_update.call(()),

                            img {
                                class: "control-button-img",
                                src: asset!("../data/assets/Edit_Button.png"),
                                alt: {I18n::AltEditEntry.tr(conf.language)}
                            }
                        }

                        button {
                            class: "control-button hoverable",
                            onclick: move |_| on_delete.call(()),

                            img {
                                class: "control-button-img",
                                src: asset!("../data/assets/Delete_Button.png"),
                                alt: {I18n::AltDeleteEntry.tr(conf.language)}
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
                        placeholder: {I18n::PlaceholderTitle.tr(conf.language)},
                        oninput: move |evt| title.set(evt.value())
                    }

                    textarea {
                        class: "editor-content-input",
                        value: "{content}",
                        placeholder: {I18n::PlaceholderContent.tr(conf.language)},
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
                            {I18n::MsgEntryEmpty.tr(conf.language)}
                        }
                    }
                }
            }
        }
    }
}


#[component]
fn Profile (is_config_opened: Signal<bool>) -> Element {
    let conf = ExConfig::load();

    rsx! {
        div {
            class: "profile-popup",

            button {
                class: "profile-button hoverable",
                onclick: move |_| is_config_opened.toggle(),
                img {},
                {I18n::BtnSettings.tr(conf.language)}
            }

            button {
                class: "profile-button hoverable",
                img {},
                {I18n::BtnImport.tr(conf.language)}
            }

            button {
                class: "profile-button hoverable",
                img {},
                {I18n::BtnExport.tr(conf.language)}
            }

            button {
                class: "profile-button hoverable",
                img {},
                {I18n::BtnAbout.tr(conf.language)}
            }
        }
    }
}


#[component]
fn Configuration () -> Element {
    rsx! {
        div {
            id: "configuration"
        }
    }
}