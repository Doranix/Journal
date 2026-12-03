use iced::mouse;
use iced::widget::{Space, button, column, container, mouse_area, row, text};
use iced::window::Direction;
use iced::{Alignment, Element, Font, Length};
use crate::ui::design::icons;
use crate::ui::design::reticle::reticle;
use crate::ui::design::theme::ThemePalette;

/// Custom frameless window titlebar island with menu button, draggable title, and window controls.
pub fn titlebar_island<'a, Message: Clone + 'a>(
    pal: &ThemePalette,
    title: &'a str,
    ui_semibold: Font,
    menu_active: bool,
    on_toggle_menu: Message,
    on_drag: Message,
    on_minimize: Message,
    on_toggle_maximize: Message,
    on_close: Message,
) -> Element<'a, Message> {
    let pal_menu = pal.clone();
    let pal_min = pal.clone();
    let pal_max = pal.clone();
    let pal_close = pal.clone();
    let pal_bar = pal.clone();

    let menu_btn = reticle(
        button(icons::icon(icons::MENU, 17.0, pal.txt_primary))
            .padding([6, 10])
            .style(move |_t, status| {
                if menu_active {
                    pal_menu.active_pill_btn_style(status)
                } else {
                    pal_menu.ghost_btn_style(status)
                }
            })
            .on_press(on_toggle_menu),
        pal.accent_solid,
    );

    let drag_zone = mouse_area(
        container(
            row![
                icons::icon(icons::JOURNAL_MARK, 17.0, pal.accent_solid),
                text(title)
                    .size(14)
                    .font(ui_semibold)
                    .color(pal.txt_primary),
            ]
            .spacing(8)
            .align_y(Alignment::Center),
        )
        .width(Length::Fill)
        .height(Length::Fill)
        .center_x(Length::Fill)
        .center_y(Length::Fill),
    )
    .on_press(on_drag);

    let controls = row![
        button(icons::icon(icons::MINIMIZE, 13.0, pal.txt_secondary))
            .width(32)
            .height(28)
            .style(move |_t, s| pal_min.ghost_btn_style(s))
            .on_press(on_minimize),
        button(icons::icon(icons::MAXIMIZE, 12.0, pal.txt_secondary))
            .width(32)
            .height(28)
            .style(move |_t, s| pal_max.ghost_btn_style(s))
            .on_press(on_toggle_maximize),
        button(icons::icon(icons::CLOSE, 13.0, pal.txt_secondary))
            .width(32)
            .height(28)
            .style(move |_t, s| match s {
                button::Status::Hovered | button::Status::Pressed => pal_close.danger_btn_style(s),
                _ => pal_close.ghost_btn_style(s),
            })
            .on_press(on_close),
    ]
    .spacing(4)
    .align_y(Alignment::Center);

    container(
        row![menu_btn, drag_zone, controls]
            .align_y(Alignment::Center)
            .spacing(6),
    )
    .width(Length::Fill)
    .height(Length::Fixed(40.0))
    .padding([0, 6])
    .style(move |_| pal_bar.island_style())
    .into()
}

/// Transparent 5px perimeter overlay enabling native OS edge/corner resizing for frameless windows.
pub fn resize_overlay<'a, Message: Clone + 'a>(
    on_resize: impl Fn(Direction) -> Message,
) -> Element<'a, Message> {
    let edge = 5.0;
    let corner = 10.0;

    let zone = |w: Length, h: Length, dir: Direction, cursor: mouse::Interaction| {
        mouse_area(Space::new().width(w).height(h))
            .interaction(cursor)
            .on_press(on_resize(dir))
    };

    let top_row = row![
        zone(
            Length::Fixed(corner),
            Length::Fixed(edge),
            Direction::NorthWest,
            mouse::Interaction::ResizingDiagonallyDown,
        ),
        zone(
            Length::Fill,
            Length::Fixed(edge),
            Direction::North,
            mouse::Interaction::ResizingVertically,
        ),
        zone(
            Length::Fixed(corner),
            Length::Fixed(edge),
            Direction::NorthEast,
            mouse::Interaction::ResizingDiagonallyUp,
        ),
    ];

    let mid_row = row![
        zone(
            Length::Fixed(edge),
            Length::Fill,
            Direction::West,
            mouse::Interaction::ResizingHorizontally,
        ),
        Space::new().width(Length::Fill).height(Length::Fill),
        zone(
            Length::Fixed(edge),
            Length::Fill,
            Direction::East,
            mouse::Interaction::ResizingHorizontally,
        ),
    ]
    .height(Length::Fill);

    let bottom_row = row![
        zone(
            Length::Fixed(corner),
            Length::Fixed(edge),
            Direction::SouthWest,
            mouse::Interaction::ResizingDiagonallyUp,
        ),
        zone(
            Length::Fill,
            Length::Fixed(edge),
            Direction::South,
            mouse::Interaction::ResizingVertically,
        ),
        zone(
            Length::Fixed(corner),
            Length::Fixed(edge),
            Direction::SouthEast,
            mouse::Interaction::ResizingDiagonallyDown,
        ),
    ];

    column![top_row, mid_row, bottom_row]
        .width(Length::Fill)
        .height(Length::Fill)
        .into()
}
