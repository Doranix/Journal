use iced::border::Radius;
use iced::mouse;
use iced::widget::canvas::{self, Canvas, Event, Frame, Geometry, Path};
use iced::{Color, Element, Length, Point, Rectangle, Renderer, Size, Theme};

pub struct WaveformView<'a, Message> {
    bars: &'a [f32],
    progress: Option<f32>,
    played_color: Color,
    unplayed_color: Color,
    cursor_color: Color,
    on_seek: Option<Box<dyn Fn(f32) -> Message + 'a>>,
}

#[derive(Default)]
pub struct WaveformState {
    dragging: bool,
}

impl<'a, Message: 'a> WaveformView<'a, Message> {
    pub fn live(
        bars: &'a [f32],
        active_color: Color,
        muted_color: Color,
    ) -> Self {
        Self {
            bars,
            progress: None,
            played_color: active_color,
            unplayed_color: muted_color,
            cursor_color: active_color,
            on_seek: None,
        }
    }

    pub fn playback(
        bars: &'a [f32],
        progress: f32,
        played_color: Color,
        unplayed_color: Color,
        cursor_color: Color,
        on_seek: impl Fn(f32) -> Message + 'a,
    ) -> Self {
        Self {
            bars,
            progress: Some(progress.clamp(0.0, 1.0)),
            played_color,
            unplayed_color,
            cursor_color,
            on_seek: Some(Box::new(on_seek)),
        }
    }

    pub fn into_element(self, height: f32) -> Element<'a, Message> {
        Canvas::new(self)
            .width(Length::Fill)
            .height(Length::Fixed(height))
            .into()
    }
}

impl<'a, Message> canvas::Program<Message> for WaveformView<'a, Message> {
    type State = WaveformState;

    fn update(
        &self,
        state: &mut Self::State,
        event: &Event,
        bounds: Rectangle,
        cursor: mouse::Cursor,
    ) -> Option<canvas::Action<Message>> {
        let on_seek = self.on_seek.as_ref()?;

        match event {
            Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)) => {
                if let Some(pos) = cursor.position_in(bounds) {
                    state.dragging = true;
                    let ratio = if bounds.width > 1.0 {
                        (pos.x / bounds.width).clamp(0.0, 1.0)
                    } else {
                        0.0
                    };
                    return Some(canvas::Action::publish(on_seek(ratio)).and_capture());
                }
            }
            Event::Mouse(mouse::Event::CursorMoved { .. }) => {
                if state.dragging {
                    if let Some(pos) = cursor.position_from(bounds.position()) {
                        let ratio = if bounds.width > 1.0 {
                            (pos.x / bounds.width).clamp(0.0, 1.0)
                        } else {
                            0.0
                        };
                        return Some(canvas::Action::publish(on_seek(ratio)).and_capture());
                    }
                }
            }
            Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)) => {
                if state.dragging {
                    state.dragging = false;
                    return Some(canvas::Action::capture());
                }
            }
            _ => {}
        }

        None
    }

    fn draw(
        &self,
        _state: &Self::State,
        renderer: &Renderer,
        _theme: &Theme,
        bounds: Rectangle,
        cursor: mouse::Cursor,
    ) -> Vec<Geometry> {
        let mut frame = Frame::new(renderer, bounds.size());
        let w = bounds.width;
        let h = bounds.height;
        if w < 4.0 || h < 4.0 {
            return vec![frame.into_geometry()];
        }

        let pad_x = 3.0_f32;
        let usable_w = (w - pad_x * 2.0).max(1.0);
        let max_h = (h - 6.0).max(4.0);
        let mid_y = h * 0.5;

        let fallback = [0.22_f32; 32];
        let samples = if self.bars.is_empty() {
            &fallback[..]
        } else {
            self.bars
        };

        let count = samples.len().max(1);
        let slot_w = usable_w / count as f32;
        let bar_w = (slot_w * 0.62).clamp(2.0, 5.5);
        let radius = Radius::new(bar_w * 0.5);

        for (idx, &amp) in samples.iter().enumerate() {
            let amp = amp.clamp(0.08, 1.0);
            let bar_h = (amp * max_h).max(4.0);
            let x = pad_x + idx as f32 * slot_w + (slot_w - bar_w) * 0.5;
            let y = mid_y - bar_h * 0.5;

            let bar_ratio = (idx as f32 + 0.5) / count as f32;
            let color = match self.progress {
                Some(p) => {
                    if bar_ratio <= p && p > 0.0 {
                        self.played_color
                    } else {
                        self.unplayed_color
                    }
                }
                None => Color {
                    a: (0.45 + amp * 0.55).clamp(0.45, 1.0),
                    ..self.played_color
                },
            };

            let bar_path = Path::rounded_rectangle(
                Point::new(x, y),
                Size::new(bar_w, bar_h),
                radius,
            );
            frame.fill(&bar_path, color);
        }

        if let Some(p) = self.progress {
            if p > 0.0 {
                let px = (pad_x + p * usable_w).clamp(pad_x, w - pad_x);
                let head = Path::rounded_rectangle(
                    Point::new(px - 1.0, 2.0),
                    Size::new(2.0, h - 4.0),
                    Radius::new(1.0),
                );
                frame.fill(&head, self.cursor_color);
            }
        }

        if self.on_seek.is_some() {
            if let Some(hover_pos) = cursor.position_in(bounds) {
                let guide = Path::rectangle(
                    Point::new(hover_pos.x, 3.0),
                    Size::new(1.0, h - 6.0),
                );
                frame.fill(
                    &guide,
                    Color {
                        a: 0.35,
                        ..self.cursor_color
                    },
                );
            }
        }

        vec![frame.into_geometry()]
    }

    fn mouse_interaction(
        &self,
        state: &Self::State,
        bounds: Rectangle,
        cursor: mouse::Cursor,
    ) -> mouse::Interaction {
        if self.on_seek.is_some() && (state.dragging || cursor.is_over(bounds)) {
            mouse::Interaction::Pointer
        } else {
            mouse::Interaction::default()
        }
    }
}
