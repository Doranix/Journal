use iced::border::{self, Radius};
use iced::gradient::{self, Gradient};
use iced::theme::Palette;
use iced::widget::{
    button, container, markdown, overlay::menu, pick_list, progress_bar, rule, scrollable,
    text_editor, text_input, toggler,
};
use iced::{Background, Border, Color, Degrees, Padding, Shadow, Theme, Vector};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum SystemMode {
    Day,
    Night,
    Morning,
    Evening,
}

impl SystemMode {
    pub const ALL: &'static [SystemMode] = &[
        SystemMode::Morning,
        SystemMode::Day,
        SystemMode::Evening,
        SystemMode::Night,
    ];
}

const fn rgb(hex: u32) -> Color {
    Color::from_rgb(
        ((hex >> 16) & 0xFF) as f32 / 255.0,
        ((hex >> 8) & 0xFF) as f32 / 255.0,
        (hex & 0xFF) as f32 / 255.0,
    )
}

const fn rgba(hex: u32, a: f32) -> Color {
    Color::from_rgba(
        ((hex >> 16) & 0xFF) as f32 / 255.0,
        ((hex >> 8) & 0xFF) as f32 / 255.0,
        (hex & 0xFF) as f32 / 255.0,
        a,
    )
}

fn lin_grad(angle_deg: f32, stops: &[(f32, Color)]) -> Gradient {
    let mut g = gradient::Linear::new(Degrees(angle_deg));
    for &(offset, color) in stops {
        g = g.add_stop(offset, color);
    }
    Gradient::Linear(g)
}

#[derive(Clone, Debug)]
pub struct ThemePalette {
    pub mode: SystemMode,
    pub is_dark: bool,
    pub canvas_stops: Vec<(f32, Color)>,
    pub glow_primary: (f32, f32, f32, Color), // (rel_x, rel_y, radius_factor, color)
    pub glow_secondary: Option<(f32, f32, f32, Color)>,
    pub bg_island: Gradient,
    pub bg_island_alt: Gradient,
    pub bg_card: Gradient,
    pub bg_card_selected: Gradient,
    pub bg_input: Color,
    pub btn_base: Gradient,
    pub btn_hover: Gradient,
    pub btn_active: Gradient,
    pub accent_gradient: Gradient,
    pub accent_solid: Color,
    pub accent_soft: Color,
    pub border_subtle: Color,
    pub border_main: Color,
    pub border_bevel: Color,
    pub shadow_color: Color,
    pub txt_primary: Color,
    pub txt_secondary: Color,
    pub txt_inverse: Color,
    pub option_bg: Color,
    pub status_success: Color,
    pub status_warning: Color,
    pub status_error: Color,
}

impl SystemMode {
    pub fn palette(&self) -> ThemePalette {
        match self {
            // НІЧ: "Темрява над океаном, де літають чайки"
            SystemMode::Night => ThemePalette {
                mode: SystemMode::Night,
                is_dark: true,
                canvas_stops: vec![
                    (0.0, rgb(0x040912)),
                    (0.48, rgb(0x081526)),
                    (1.0, rgb(0x0E233A)),
                ],
                glow_primary: (0.78, 0.14, 0.45, rgba(0x7EB2D6, 0.16)),
                glow_secondary: Some((0.20, 0.85, 0.40, rgba(0x2D6B8E, 0.14))),
                bg_island: lin_grad(160.0, &[(0.0, rgb(0x102134)), (1.0, rgb(0x091524))]),
                bg_island_alt: lin_grad(150.0, &[(0.0, rgb(0x142940)), (1.0, rgb(0x0B192A))]),
                bg_card: lin_grad(140.0, &[(0.0, rgb(0x12263D)), (1.0, rgb(0x0D1C2E))]),
                bg_card_selected: lin_grad(
                    135.0,
                    &[
                        (0.0, rgb(0x1E3E61)),
                        (0.60, rgb(0x152E4A)),
                        (1.0, rgb(0x1C3754)),
                    ],
                ),
                bg_input: rgb(0x0A1726),
                btn_base: lin_grad(140.0, &[(0.0, rgb(0x18324E)), (1.0, rgb(0x102338))]),
                btn_hover: lin_grad(
                    135.0,
                    &[
                        (0.0, rgb(0x2B527A)),
                        (0.55, rgb(0x1D3D5E)),
                        (1.0, rgb(0x16304C)),
                    ],
                ),
                btn_active: lin_grad(140.0, &[(0.0, rgb(0x0A1726)), (1.0, rgb(0x122840))]),
                accent_gradient: lin_grad(
                    135.0,
                    &[
                        (0.0, rgb(0x9AD4E6)),
                        (0.55, rgb(0x4E93B5)),
                        (1.0, rgb(0x2D6B8E)),
                    ],
                ),
                accent_solid: rgb(0x7DC0DB),
                accent_soft: rgba(0x7DC0DB, 0.16),
                border_subtle: rgba(0x94BDDB, 0.16),
                border_main: rgba(0x94BDDB, 0.28),
                border_bevel: rgba(0xDAECF8, 0.42),
                shadow_color: rgba(0x02060E, 0.45),
                txt_primary: rgb(0xEDF4FA),
                txt_secondary: rgb(0x94AFC7),
                txt_inverse: rgb(0x06121F),
                option_bg: rgb(0x0D1D30),
                status_success: rgb(0x4DAEA0),
                status_warning: rgb(0xD6A654),
                status_error: rgb(0xD45A68),
            },

            // РАНОК: "Торт на святковому столі при світлі раннього сонця"
            SystemMode::Morning => ThemePalette {
                mode: SystemMode::Morning,
                is_dark: false,
                canvas_stops: vec![
                    (0.0, rgb(0xE6D1BA)),
                    (0.50, rgb(0xF0DFCB)),
                    (1.0, rgb(0xE4C9B6)),
                ],
                glow_primary: (0.18, 0.12, 0.48, rgba(0xFFE0AC, 0.55)),
                glow_secondary: Some((0.86, 0.88, 0.44, rgba(0xE8A998, 0.34))),
                bg_island: lin_grad(160.0, &[(0.0, rgb(0xFBF4EA)), (1.0, rgb(0xF3E6D5))]),
                bg_island_alt: lin_grad(155.0, &[(0.0, rgb(0xFDF7EF)), (1.0, rgb(0xF6EADA))]),
                bg_card: lin_grad(140.0, &[(0.0, rgb(0xFCF7F0)), (1.0, rgb(0xF4E8D8))]),
                bg_card_selected: lin_grad(
                    135.0,
                    &[
                        (0.0, rgb(0xFCEAD4)),
                        (0.60, rgb(0xF5D5B6)),
                        (1.0, rgb(0xF1C9BA)),
                    ],
                ),
                bg_input: rgb(0xFAF3E8),
                btn_base: lin_grad(140.0, &[(0.0, rgb(0xF7EBDC)), (1.0, rgb(0xEAD6BE))]),
                btn_hover: lin_grad(
                    135.0,
                    &[
                        (0.0, rgb(0xFCE3C2)),
                        (0.55, rgb(0xF2C79B)),
                        (1.0, rgb(0xEAB8A5)),
                    ],
                ),
                btn_active: lin_grad(140.0, &[(0.0, rgb(0xDFC4A7)), (1.0, rgb(0xECD7C0))]),
                accent_gradient: lin_grad(
                    135.0,
                    &[
                        (0.0, rgb(0xE39652)),
                        (0.55, rgb(0xC96B52)),
                        (1.0, rgb(0xB5545E)),
                    ],
                ),
                accent_solid: rgb(0xC46A4A),
                accent_soft: rgba(0xD4764C, 0.16),
                border_subtle: rgba(0x946648, 0.18),
                border_main: rgba(0x946648, 0.32),
                border_bevel: rgba(0xFFFBF5, 0.88),
                shadow_color: rgba(0x6B442A, 0.14),
                txt_primary: rgb(0x2F1E16),
                txt_secondary: rgb(0x735445),
                txt_inverse: rgb(0xFFFBF6),
                option_bg: rgb(0xF8EFE3),
                status_success: rgb(0x558F62),
                status_warning: rgb(0xCC8031),
                status_error: rgb(0xBA4856),
            },

            // ДЕНЬ: "Туманне небо, затягнуте хмарами, з-під якого проглядає сонце"
            SystemMode::Day => ThemePalette {
                mode: SystemMode::Day,
                is_dark: false,
                canvas_stops: vec![
                    (0.0, rgb(0xC3CED8)),
                    (0.52, rgb(0xD3DCE3)),
                    (1.0, rgb(0xDDDAD0)),
                ],
                glow_primary: (0.76, 0.14, 0.46, rgba(0xF6E0AE, 0.48)),
                glow_secondary: Some((0.22, 0.82, 0.42, rgba(0xA6BCCF, 0.25))),
                bg_island: lin_grad(
                    160.0,
                    &[
                        (0.0, rgb(0xE9EEF2)),
                        (0.68, rgb(0xDDE4EA)),
                        (1.0, rgb(0xE8E5DC)),
                    ],
                ),
                bg_island_alt: lin_grad(155.0, &[(0.0, rgb(0xEEF2F5)), (1.0, rgb(0xE3E8ED))]),
                bg_card: lin_grad(
                    140.0,
                    &[
                        (0.0, rgb(0xEFF2F5)),
                        (0.72, rgb(0xE4E9EE)),
                        (1.0, rgb(0xECEAE2)),
                    ],
                ),
                bg_card_selected: lin_grad(
                    135.0,
                    &[
                        (0.0, rgb(0xEFE9D7)),
                        (0.58, rgb(0xDDE6EE)),
                        (1.0, rgb(0xCFDCE6)),
                    ],
                ),
                bg_input: rgb(0xEEF2F5),
                btn_base: lin_grad(140.0, &[(0.0, rgb(0xE8EDF1)), (1.0, rgb(0xD5DEE6))]),
                btn_hover: lin_grad(
                    135.0,
                    &[
                        (0.0, rgb(0xF3EAD4)),
                        (0.55, rgb(0xDFE7ED)),
                        (1.0, rgb(0xCBD8E2)),
                    ],
                ),
                btn_active: lin_grad(140.0, &[(0.0, rgb(0xC3CFD9)), (1.0, rgb(0xD6E0E8))]),
                accent_gradient: lin_grad(
                    135.0,
                    &[
                        (0.0, rgb(0x5F8AA8)),
                        (0.62, rgb(0x446D8A)),
                        (1.0, rgb(0xB58F4B)),
                    ],
                ),
                accent_solid: rgb(0x4A7491),
                accent_soft: rgba(0x4A7491, 0.14),
                border_subtle: rgba(0x4A6075, 0.18),
                border_main: rgba(0x4A6075, 0.32),
                border_bevel: rgba(0xFCFDFE, 0.85),
                shadow_color: rgba(0x2A3A4A, 0.13),
                txt_primary: rgb(0x1E2934),
                txt_secondary: rgb(0x526271),
                txt_inverse: rgb(0xF6F9FB),
                option_bg: rgb(0xE9EEF2),
                status_success: rgb(0x488C6F),
                status_warning: rgb(0xBA8733),
                status_error: rgb(0xB34651),
            },

            // ВЕЧІР: "Океанічний бриз, що контрастує з сідаючим вечірнім сонцем"
            SystemMode::Evening => ThemePalette {
                mode: SystemMode::Evening,
                is_dark: true,
                canvas_stops: vec![
                    (0.0, rgb(0x091326)),
                    (0.48, rgb(0x131E3E)),
                    (1.0, rgb(0x241333)),
                ],
                glow_primary: (0.85, 0.18, 0.45, rgba(0xF2A956, 0.22)),
                glow_secondary: Some((0.14, 0.84, 0.48, rgba(0x3A7CA5, 0.22))),
                bg_island: lin_grad(160.0, &[(0.0, rgb(0x132242)), (1.0, rgb(0x171633))]),
                bg_island_alt: lin_grad(155.0, &[(0.0, rgb(0x16294E)), (1.0, rgb(0x1C1638))]),
                bg_card: lin_grad(
                    140.0,
                    &[
                        (0.0, rgb(0x182E57)),
                        (0.62, rgb(0x1B2447)),
                        (1.0, rgb(0x241B40)),
                    ],
                ),
                bg_card_selected: lin_grad(
                    135.0,
                    &[
                        (0.0, rgb(0x27487D)),
                        (0.55, rgb(0x243366)),
                        (1.0, rgb(0x3B2559)),
                    ],
                ),
                bg_input: rgb(0x0F1C37),
                btn_base: lin_grad(
                    140.0,
                    &[
                        (0.0, rgb(0x223E70)),
                        (0.62, rgb(0x172A50)),
                        (1.0, rgb(0x261B44)),
                    ],
                ),
                btn_hover: lin_grad(
                    135.0,
                    &[
                        (0.0, rgb(0xEEB257)),
                        (0.28, rgb(0xC47438)),
                        (0.72, rgb(0x2C4C82)),
                        (1.0, rgb(0x472866)),
                    ],
                ),
                btn_active: lin_grad(140.0, &[(0.0, rgb(0x0C162D)), (1.0, rgb(0x172B52))]),
                accent_gradient: lin_grad(
                    135.0,
                    &[
                        (0.0, rgb(0xF4BE64)),
                        (0.52, rgb(0xDB7A3E)),
                        (1.0, rgb(0x428BB8)),
                    ],
                ),
                accent_solid: rgb(0xF0B65B),
                accent_soft: rgba(0xF0B65B, 0.16),
                border_subtle: rgba(0x82A8DC, 0.18),
                border_main: rgba(0x82A8DC, 0.32),
                border_bevel: rgba(0xBAD6F5, 0.42),
                shadow_color: rgba(0x050816, 0.48),
                txt_primary: rgb(0xF3F6FB),
                txt_secondary: rgb(0xA1B2CC),
                txt_inverse: rgb(0x0C1324),
                option_bg: rgb(0x152342),
                status_success: rgb(0x4CAEC9),
                status_warning: rgb(0xEDBA52),
                status_error: rgb(0xC95274),
            },
        }
    }
}

impl ThemePalette {
    pub fn to_iced_theme(&self) -> Theme {
        let name = match self.mode {
            SystemMode::Night => "Journal Night",
            SystemMode::Morning => "Journal Morning",
            SystemMode::Day => "Journal Day",
            SystemMode::Evening => "Journal Evening",
        };
        Theme::custom(
            name,
            Palette {
                background: self.bg_input,
                text: self.txt_primary,
                primary: self.accent_solid,
                success: self.status_success,
                warning: self.status_warning,
                danger: self.status_error,
            },
        )
    }

    pub fn island_shadow(&self) -> Shadow {
        Shadow {
            color: self.shadow_color,
            offset: Vector::new(0.0, 5.0),
            blur_radius: 16.0,
        }
    }

    pub fn island_style(&self) -> container::Style {
        container::Style {
            text_color: Some(self.txt_primary),
            background: Some(Background::Gradient(self.bg_island)),
            border: Border {
                color: self.border_main,
                width: 1.0,
                radius: Radius::new(14.0),
            },
            shadow: self.island_shadow(),
            snap: true,
        }
    }

    pub fn island_alt_style(&self) -> container::Style {
        container::Style {
            text_color: Some(self.txt_primary),
            background: Some(Background::Gradient(self.bg_island_alt)),
            border: Border {
                color: self.border_bevel,
                width: 1.0,
                radius: Radius::new(14.0),
            },
            shadow: Shadow {
                color: self.shadow_color,
                offset: Vector::new(0.0, 10.0),
                blur_radius: 26.0,
            },
            snap: true,
        }
    }

    pub fn card_style(&self, selected: bool) -> container::Style {
        container::Style {
            text_color: Some(self.txt_primary),
            background: Some(Background::Gradient(if selected {
                self.bg_card_selected
            } else {
                self.bg_card
            })),
            border: Border {
                color: if selected {
                    self.accent_solid
                } else {
                    self.border_subtle
                },
                width: if selected { 1.4 } else { 1.0 },
                radius: Radius::new(10.0),
            },
            shadow: Shadow::default(),
            snap: true,
        }
    }

    pub fn primary_btn_style(&self, status: button::Status) -> button::Style {
        let bg = match status {
            button::Status::Pressed => Background::Gradient(self.btn_active),
            _ => Background::Gradient(self.accent_gradient),
        };
        let border_color = match status {
            button::Status::Hovered => self.border_bevel,
            _ => Color::TRANSPARENT,
        };
        button::Style {
            background: Some(bg),
            text_color: self.txt_inverse,
            border: Border {
                color: border_color,
                width: 1.0,
                radius: Radius::new(10.0),
            },
            shadow: Shadow {
                color: self.shadow_color,
                offset: Vector::new(0.0, 3.0),
                blur_radius: 8.0,
            },
            snap: true,
        }
    }

    pub fn secondary_btn_style(&self, status: button::Status) -> button::Style {
        let (bg, border_c) = match status {
            button::Status::Hovered => (Background::Gradient(self.btn_hover), self.border_bevel),
            button::Status::Pressed => (Background::Gradient(self.btn_active), self.accent_solid),
            button::Status::Disabled => (
                Background::Color(Color {
                    a: 0.45,
                    ..self.bg_input
                }),
                self.border_subtle,
            ),
            button::Status::Active => (Background::Gradient(self.btn_base), self.border_main),
        };
        let text_color = if status == button::Status::Disabled {
            self.txt_secondary
        } else {
            self.txt_primary
        };
        button::Style {
            background: Some(bg),
            text_color,
            border: Border {
                color: border_c,
                width: 1.0,
                radius: Radius::new(9.0),
            },
            shadow: Shadow::default(),
            snap: true,
        }
    }

    pub fn active_pill_btn_style(&self, status: button::Status) -> button::Style {
        let bg = match status {
            button::Status::Hovered => Background::Gradient(self.btn_hover),
            _ => Background::Color(self.accent_soft),
        };
        button::Style {
            background: Some(bg),
            text_color: self.accent_solid,
            border: Border {
                color: self.accent_solid,
                width: 1.0,
                radius: Radius::new(9.0),
            },
            shadow: Shadow::default(),
            snap: true,
        }
    }

    pub fn ghost_btn_style(&self, status: button::Status) -> button::Style {
        let (bg, border_c) = match status {
            button::Status::Hovered => (Background::Gradient(self.btn_base), self.border_main),
            button::Status::Pressed => (Background::Gradient(self.btn_active), self.accent_solid),
            _ => (Background::Color(Color::TRANSPARENT), Color::TRANSPARENT),
        };
        button::Style {
            background: Some(bg),
            text_color: self.txt_primary,
            border: Border {
                color: border_c,
                width: 1.0,
                radius: Radius::new(8.0),
            },
            shadow: Shadow::default(),
            snap: true,
        }
    }

    pub fn danger_btn_style(&self, status: button::Status) -> button::Style {
        let bg = match status {
            button::Status::Hovered => Color {
                a: 0.9,
                ..self.status_error
            },
            _ => self.status_error,
        };
        button::Style {
            background: Some(Background::Color(bg)),
            text_color: self.txt_inverse,
            border: Border {
                color: Color::TRANSPARENT,
                width: 1.0,
                radius: Radius::new(9.0),
            },
            shadow: Shadow::default(),
            snap: true,
        }
    }

    pub fn danger_ghost_btn_style(&self, status: button::Status) -> button::Style {
        match status {
            button::Status::Hovered | button::Status::Pressed => self.danger_btn_style(status),
            _ => button::Style {
                background: Some(Background::Gradient(self.btn_base)),
                text_color: self.txt_secondary,
                border: Border {
                    color: self.border_main,
                    width: 1.0,
                    radius: Radius::new(9.0),
                },
                shadow: Shadow::default(),
                snap: true,
            },
        }
    }

    pub fn recording_btn_style(&self, _status: button::Status) -> button::Style {
        button::Style {
            background: Some(Background::Color(self.status_error)),
            text_color: self.txt_inverse,
            border: Border {
                color: self.border_bevel,
                width: 1.0,
                radius: Radius::new(9.0),
            },
            shadow: Shadow::default(),
            snap: true,
        }
    }

    pub fn input_style(&self, status: text_input::Status) -> text_input::Style {
        let border_color = match status {
            text_input::Status::Focused { .. } => self.accent_solid,
            text_input::Status::Hovered => self.border_main,
            _ => self.border_subtle,
        };
        text_input::Style {
            background: Background::Color(self.bg_input),
            border: Border {
                color: border_color,
                width: 1.0,
                radius: Radius::new(9.0),
            },
            icon: self.txt_secondary,
            placeholder: Color {
                a: 0.65,
                ..self.txt_secondary
            },
            value: self.txt_primary,
            selection: self.accent_soft,
        }
    }

    pub fn title_input_style(&self, status: text_input::Status) -> text_input::Style {
        let border_color = match status {
            text_input::Status::Focused { .. } => self.accent_solid,
            _ => self.border_subtle,
        };
        text_input::Style {
            background: Background::Color(Color::TRANSPARENT),
            border: Border {
                color: border_color,
                width: 1.0,
                radius: Radius::new(8.0),
            },
            icon: self.txt_secondary,
            placeholder: Color {
                a: 0.55,
                ..self.txt_secondary
            },
            value: self.txt_primary,
            selection: self.accent_soft,
        }
    }

    pub fn editor_style(&self, status: text_editor::Status) -> text_editor::Style {
        let border_color = match status {
            text_editor::Status::Focused { .. } => self.accent_solid,
            text_editor::Status::Hovered => self.border_main,
            _ => self.border_subtle,
        };
        text_editor::Style {
            background: Background::Color(self.bg_input),
            border: Border {
                color: border_color,
                width: 1.0,
                radius: Radius::new(11.0),
            },
            placeholder: Color {
                a: 0.6,
                ..self.txt_secondary
            },
            value: self.txt_primary,
            selection: self.accent_soft,
        }
    }

    pub fn pick_list_style(&self, status: pick_list::Status) -> pick_list::Style {
        let border_color = match status {
            pick_list::Status::Hovered | pick_list::Status::Opened { .. } => self.accent_solid,
            pick_list::Status::Active => self.border_main,
        };
        pick_list::Style {
            text_color: self.txt_primary,
            placeholder_color: self.txt_secondary,
            handle_color: self.txt_secondary,
            background: Background::Gradient(self.btn_base),
            border: Border {
                color: border_color,
                width: 1.0,
                radius: Radius::new(9.0),
            },
        }
    }

    pub fn menu_style(&self) -> menu::Style {
        menu::Style {
            background: Background::Color(self.option_bg),
            border: Border {
                color: self.border_main,
                width: 1.0,
                radius: Radius::new(9.0),
            },
            text_color: self.txt_primary,
            selected_text_color: self.txt_inverse,
            selected_background: Background::Color(self.accent_solid),
            shadow: self.island_shadow(),
        }
    }

    pub fn toggler_style(&self, status: toggler::Status) -> toggler::Style {
        let (is_toggled, disabled) = match status {
            toggler::Status::Active { is_toggled } | toggler::Status::Hovered { is_toggled } => {
                (is_toggled, false)
            }
            toggler::Status::Disabled { is_toggled } => (is_toggled, true),
        };
        let background = if is_toggled && !disabled {
            Background::Gradient(self.accent_gradient)
        } else {
            Background::Color(self.bg_input)
        };
        let foreground = if is_toggled {
            Background::Color(self.txt_inverse)
        } else {
            Background::Color(self.txt_secondary)
        };
        toggler::Style {
            background,
            background_border_width: 1.0,
            background_border_color: if is_toggled {
                Color::TRANSPARENT
            } else {
                self.border_main
            },
            foreground,
            foreground_border_width: 0.0,
            foreground_border_color: Color::TRANSPARENT,
            text_color: Some(self.txt_primary),
            border_radius: Some(Radius::new(14.0)),
            padding_ratio: 0.14,
        }
    }

    pub fn scrollable_style(&self, status: scrollable::Status) -> scrollable::Style {
        let hovered = matches!(
            status,
            scrollable::Status::Hovered {
                is_vertical_scrollbar_hovered: true,
                ..
            } | scrollable::Status::Dragged {
                is_vertical_scrollbar_dragged: true,
                ..
            }
        );
        let rail = scrollable::Rail {
            background: None,
            border: border::rounded(4),
            scroller: scrollable::Scroller {
                background: Background::Color(if hovered {
                    self.accent_solid
                } else {
                    self.border_main
                }),
                border: border::rounded(4),
            },
        };
        scrollable::Style {
            container: container::Style::default(),
            vertical_rail: rail,
            horizontal_rail: rail,
            gap: None,
            auto_scroll: scrollable::AutoScroll {
                background: Background::Color(self.option_bg),
                border: Border {
                    color: self.border_main,
                    width: 1.0,
                    radius: Radius::new(99.0),
                },
                shadow: self.island_shadow(),
                icon: self.txt_primary,
            },
        }
    }

    pub fn rule_style(&self) -> rule::Style {
        rule::Style {
            color: self.border_subtle,
            radius: Radius::new(1.0),
            fill_mode: rule::FillMode::Full,
            snap: true,
        }
    }

    pub fn progress_bar_style(&self) -> progress_bar::Style {
        progress_bar::Style {
            background: Background::Color(self.bg_input),
            bar: Background::Gradient(self.accent_gradient),
            border: Border {
                color: self.border_subtle,
                width: 1.0,
                radius: Radius::new(6.0),
            },
        }
    }

    pub fn markdown_settings(&self) -> markdown::Settings {
        let mut settings = markdown::Settings::with_text_size(
            17,
            markdown::Style {
                font: crate::ui::design::fonts::FONT_LORA_REGULAR,
                inline_code_highlight: markdown::Highlight {
                    background: Background::Color(self.bg_input),
                    border: Border {
                        color: self.border_subtle,
                        width: 1.0,
                        radius: Radius::new(5.0),
                    },
                },
                inline_code_padding: Padding::from([1.0, 5.0]),
                inline_code_color: self.accent_solid,
                inline_code_font: crate::ui::design::fonts::FONT_LORA_REGULAR,
                code_block_font: crate::ui::design::fonts::FONT_LORA_REGULAR,
                link_color: self.accent_solid,
            },
        );
        settings.h1_size = iced::Pixels(30.0);
        settings.h2_size = iced::Pixels(24.0);
        settings.h3_size = iced::Pixels(20.0);
        settings.h4_size = iced::Pixels(18.0);
        settings.code_size = iced::Pixels(15.0);
        settings.spacing = iced::Pixels(16.0);
        settings
    }
}
