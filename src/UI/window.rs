use dioxus::desktop::{window, Config, LogicalSize, WindowBuilder};
use dioxus::prelude::*;
use crate::UI::color::{SystemMode, ThemeSlot};


pub struct ExWindow {
    width: u32,
    height: u32,
    title: String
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
        // Визначення змінних під кольори
        let text_main_color       = ThemeSlot::TextMain.hex(&SystemMode::Night);
        let border_color          = ThemeSlot::Border.hex(&SystemMode::Night);
        let background_color      = ThemeSlot::Background.hex(&SystemMode::Night);
        let sidebar_surface_color = ThemeSlot::SidebarSurface.hex(&SystemMode::Night);
        let surface_color         = ThemeSlot::Surface.hex(&SystemMode::Night);
        let surface_color_hover   = ThemeSlot::SurfaceHover.hex(&SystemMode::Night);
        let text_muted_color      = ThemeSlot::TextMuted.hex(&SystemMode::Night);
        let text_on_accent_color  = ThemeSlot::TextOnAccent.hex(&SystemMode::Night);
        let accent_color          = ThemeSlot::Accent.hex(&SystemMode::Night);
        let accent_hover_color    = ThemeSlot::AccentHover.hex(&SystemMode::Night);
        let critical_alert_color  = ThemeSlot::CriticalAlert.hex(&SystemMode::Night);

        // Фізичне вікно ОС
        let window_setup = WindowBuilder::new()
            .with_title(self.title.clone())
            .with_inner_size(LogicalSize::new(self.width, self.height))
            .with_resizable(true)
            .with_decorations(false)
            .with_transparent(true)
            .with_window_icon(None);

        let head_styles = format!(r#"
            <!-- Змушуємо рендер ігнорувати дефолтні поля -->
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

            <!-- Підключення зовнішніх модулів стилізації -->
            <style>{}</style>
            <style>{}</style>
        "#,
        include_str!("styles/window.css"),
        include_str!("styles/layout.css"));

        // Налаштування Dioxus
        let config = Config::new()
            .with_window(window_setup)
            .with_custom_head(head_styles);

        // Запуск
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
            style: "
                background: var(--surface-color);

            ",

            button {
                class: "button-profile",
                "✦"
            }

            div {
                class: "drag-zone",

                onmousedown: |_| {
                    window().drag();
                },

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

                // -- ЗГОРТАННЯ ВІКНА --
                button {
                    class: "window-control-button",

                    onclick: |_| {
                        window().set_minimized(true);
                    },

                    "▁"
                }

                // -- МАКСИМІЗАЦІЯ / МІНІМІЗАЦІЯ РОЗМІРІВ ВІКНА --
                button {
                    class: "window-control-button",

                    onclick: move |_| {

                        if is_window_maximized() {

                            window().set_maximized(false);
                            is_window_maximized.set(false);

                        } else {

                            window().set_maximized(true);
                            is_window_maximized.set(true);

                        }

                    },

                    "▢"
                }

                // -- ЗАКРИТИ ВІКНО --
                button {
                    class: "window-control-button",

                    onclick: |_| {
                        window().close();
                    },

                    "✖"
                }
            }
        }
    }
}


#[component]
fn WindowLayout() -> Element {
    let background_color = ThemeSlot::Background.hex(&SystemMode::Night);

    rsx! {
        div {
            class: "window",



            {WindowHead()}

            div {
                class: "main-layout", // Робоча область

                div {
                    class: "header-layout", // Розмітка керуючої області

                    div {
                        class: "controls", // Елементи керування записом

                        // Кнопка лодавання запису
                        button {
                            class: "control-button",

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
                        },

                        // Кнопка редактування запису
                        button {
                            class: "control-button",
                            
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
                        },

                        // Кнопка скасування
                        button {
                            class: "control-button",
                            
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
                        },

                        // Кнопка видалення запису
                        button {
                            class: "control-button",
                            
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
                                line { x1: "14", y1: "11", x2: "14", y2: "17" }
                            }
                        }
                    }

                    div {
                        class: "short-info-field" // Поле стислої інформації
                    }

                    div {
                        class: "search-field" // Поле пошуку
                    }
                }

                div {
                    class: "body-layout", // Розмітка робочої області

                    div {
                        class: "sidebar", // Бічна панель / список записів

                        h2 {
                            class: "sidebar-title",

                            "Записи"
                        }
                    }

                    div {
                        class: "work-region" // Область роботи із записом
                    }
                }
            }
        }
    }
}