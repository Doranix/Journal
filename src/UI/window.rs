use chrono::Local;
use dioxus::desktop::{window, Config, LogicalSize, WindowBuilder};
use dioxus::prelude::*;
use crate::UI::color::ThemeSlot;
use crate::Core::configuration::ExConfig;
use crate::Core::entry::Entry;
use crate::Core::journal::Journal;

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
        let config_theme = &ExConfig::load().theme;

        // Визначення змінних під кольори
        let text_main_color       = ThemeSlot::TextMain.hex(config_theme);
        let border_color          = ThemeSlot::Border.hex(config_theme);
        let background_color      = ThemeSlot::Background.hex(config_theme);
        let sidebar_surface_color = ThemeSlot::SidebarSurface.hex(config_theme);
        let surface_color         = ThemeSlot::Surface.hex(config_theme);
        let surface_color_hover   = ThemeSlot::SurfaceHover.hex(config_theme);
        let text_muted_color      = ThemeSlot::TextMuted.hex(config_theme);
        let text_on_accent_color  = ThemeSlot::TextOnAccent.hex(config_theme);
        let accent_color          = ThemeSlot::Accent.hex(config_theme);
        let accent_hover_color    = ThemeSlot::AccentHover.hex(config_theme);
        let critical_alert_color  = ThemeSlot::CriticalAlert.hex(config_theme);

        let window_setup = WindowBuilder::new()
            .with_title(self.title.clone())
            .with_inner_size(LogicalSize::new(self.width, self.height))
            .with_resizable(true)
            .with_decorations(false)
            .with_transparent(true)
            .with_window_icon(None);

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
                    --text-main-color: {text_main_color};
                    --border-color: {border_color};
                    --background-color: {background_color};
                    --sidebar-surface-color: {sidebar_surface_color};
                    --surface-color: {surface_color};
                    --surface-color-hover: {surface_color_hover};
                    --text-muted-color: {text_muted_color};
                    --text-on-accent-color: {text_on_accent_color};
                    --accent-color: {accent_color};
                    --accent-color-hover: {accent_hover_color};
                    --critical-alert-color: {critical_alert_color};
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
    let title = window().title();

    rsx! {
        div {
            class: "head",
            style: "background: var(--surface-color);",

            button {
                class: "button-profile",
                "✦"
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

                    svg {
                        class: "icon",
                        xmlns: "http://www.w3.org/2000/svg",
                        width: 20,
                        height: 20,
                        fill: "#b6df26",
                        view_box: "0 0 256 256",
                        path { d: "M184,112a8,8,0,0,1-8,8H112a8,8,0,0,1,0-16h64A8,8,0,0,1,184,112Zm-8,24H112a8,8,0,0,0,0,16h64a8,8,0,0,0,0-16Zm48-88V208a16,16,0,0,1-16,16H48a16,16,0,0,1-16-16V48A16,16,0,0,1,48,32H208A16,16,0,0,1,224,48ZM48,208H72V48H48Zm160,0V48H88V208H208Z" }
                    }
                }
            }

            div {
                class: "controller-buttons-container",

                button {
                    class: "window-control-button",
                    onclick: |_| { window().set_minimized(true); },
                    "▁"
                }

                button {
                    class: "window-control-button",
                    onclick: move |_| {
                        let state = !is_window_maximized();
                        window().set_maximized(state);
                        is_window_maximized.set(state);
                    },
                    "▢"
                }

                button {
                    class: "window-control-button",
                    onclick: |_| { window().close(); },
                    "✖"
                }
            }
        }
    }
}

#[component]
fn WindowLayout() -> Element {
    let mut journal = use_signal(Journal::load);
    let mut selected_id = use_signal(|| None::<u64>);
    let mut search_query = use_signal(String::new);
    let config = use_signal(ExConfig::load);
    let mut edit_mode = use_signal(|| false);

    // Безопасна синхронізація автозбереження через реактивний ефект
    use_effect(move || {
        let is_autosave = config.read().autosave;
        if is_autosave {
            journal.read().save();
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

                    div {
                        class: "controls",

                        button {
                            class: "control-button",
                            onclick: move |_| {
                                let id = journal.write().add_entry(
                                    format!("{}", Local::now().format("%d-%m-%Y")),
                                    String::new()
                                );
                                selected_id.set(Some(id));
                                edit_mode.set(true);
                            },

                            svg {
                                width: "24",
                                height: "24",
                                view_box: "0 0 24 24",
                                fill: "none",
                                stroke: "currentColor",
                                stroke_width: "2",
                                stroke_linecap: "round",
                                stroke_linejoin: "round",
                                class: "icon-add",
                                line { x1: "12", y1: "5", x2: "12", y2: "19" }
                                line { x1: "5", y1: "12", x2: "19", y2: "12" }
                            }
                        }
                    }

                    div { class: "short-info-field" }

                    div {
                        class: "search-field",
                        input {
                            placeholder: "🔍 пошук. . . ",
                            value: "{search_query}",
                            oninput: move |evt| search_query.set(evt.value())
                        }
                    }
                }

                div {
                    class: "body-layout",

                    div {
                        class: "sidebar",

                        h2 {
                            class: "sidebar-title",
                            "Записи"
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
                                    "Немає записів"
                                } else {
                                    "Нічого не знайдено"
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
                                "Оберіть запис або створіть новий"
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
            class: "{card_class}",
            onclick: move |_| onclick.call(()),

            div {
                class: "entry_title",
                "{entry.title}"
            }

            div {
                class: "entry_date",
                "{entry.date.get_date()}"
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
                            class: "control-button",
                            onclick: move |_| on_save.call((title(), content())),
                            "💾"
                        }

                        button {
                            class: "control-button",
                            onclick: move |_| on_cancel.call(()),

                            svg {
                                width: "24",
                                height: "24",
                                view_box: "0 0 24 24",
                                fill: "none",
                                stroke: "currentColor",
                                stroke_width: "2",
                                stroke_linecap: "round",
                                stroke_linejoin: "round",
                                class: "icon-undo",
                                polyline { points: "1 4 1 10 7 10" }
                                path { d: "M3.51 15a9 9 0 1 0 2.13-9.36L1 10" }
                            }
                        }
                    } else {
                        button {
                            class: "control-button",
                            onclick: move |_| on_update.call(()),

                            svg {
                                width: "24",
                                height: "24",
                                view_box: "0 0 24 24",
                                fill: "none",
                                stroke: "currentColor",
                                stroke_width: "2",
                                stroke_linecap: "round",
                                stroke_linejoin: "round",
                                class: "icon-edit",
                                path { d: "M11 4H4a2 2 0 0 0-2 2v14a2 2 0 0 0 2 2h14a2 2 0 0 0 2-2v-7" }
                                path { d: "M18.5 2.5a2.121 2.121 0 1 1 3 3L12 15l-4 1 1-4 9.5-9.5z" }
                            }
                        }

                        button {
                            class: "control-button",
                            onclick: move |_| on_delete.call(()),

                            svg {
                                width: "24",
                                height: "24",
                                view_box: "0 0 24 24",
                                fill: "none",
                                stroke: "currentColor",
                                stroke_width: "2",
                                stroke_linecap: "round",
                                stroke_linejoin: "round",
                                class: "icon-delete",
                                polyline { points: "3 6 5 6 21 6" }
                                path { d: "M19 6v14a2 2 0 0 1-2 2H7a2 2 0 0 1-2-2V6m3 0V4a2 2 0 0 1 2-2h4a2 2 0 0 1 2 2v2" }
                                line { x1: "10", y1: "11", x2: "10", y2: "17" }
                                line { x1: "14", y1: "14", x2: "14", y2: "17" }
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
                        placeholder: "Заголовок... ",
                        oninput: move |evt| title.set(evt.value())
                    }

                    textarea {
                        class: "editor-content-input",
                        value: "{content}",
                        placeholder: "Почніть писати. . . ",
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
                            "Цей запис порожній. Натисніть \"Редагувати\", щоб додати текст."
                        }
                    }
                }
            }
        }
    }
}