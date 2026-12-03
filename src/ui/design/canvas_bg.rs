use iced::mouse;
use iced::widget::canvas::{self, Frame, Geometry, Path, Stroke, gradient};
use iced::{Color, Point, Rectangle, Renderer, Theme};
use crate::ui::design::theme::SystemMode;

pub struct AtmosphericBg<'a> {
    pub mode: SystemMode,
    pub cache: &'a canvas::Cache,
}

impl<Message> canvas::Program<Message> for AtmosphericBg<'_> {
    type State = ();

    fn draw(
        &self,
        _state: &Self::State,
        renderer: &Renderer,
        _theme: &Theme,
        bounds: Rectangle,
        _cursor: mouse::Cursor,
    ) -> Vec<Geometry> {
        let geom = self.cache.draw(renderer, bounds.size(), |frame: &mut Frame| {
            let pal = self.mode.palette();

            // 1. Base multi-stop diagonal gradient
            let mut lin = gradient::Linear::new(
                Point::new(0.0, 0.0),
                Point::new(bounds.width * 0.72, bounds.height),
            );
            for &(offset, color) in &pal.canvas_stops {
                lin = lin.add_stop(offset, color);
            }
            frame.fill_rectangle(Point::ORIGIN, bounds.size(), lin);

            // 2. Soft layered radial glow spots (cached once per theme/resize)
            let dim = bounds.width.max(bounds.height);
            draw_soft_glow(
                frame,
                Point::new(bounds.width * pal.glow_primary.0, bounds.height * pal.glow_primary.1),
                dim * pal.glow_primary.2,
                pal.glow_primary.3,
            );

            if let Some((rx, ry, rf, col)) = pal.glow_secondary {
                draw_soft_glow(
                    frame,
                    Point::new(bounds.width * rx, bounds.height * ry),
                    dim * rf,
                    col,
                );
            }

            // 3. Signature Night detail: faint moonlit seagulls gliding over the dark ocean
            if self.mode == SystemMode::Night {
                let gull_color = Color {
                    a: 0.14,
                    ..pal.txt_primary
                };
                draw_gull(frame, Point::new(bounds.width * 0.73, bounds.height * 0.17), 13.0, gull_color);
                draw_gull(frame, Point::new(bounds.width * 0.77, bounds.height * 0.14), 9.0, gull_color);
                draw_gull(frame, Point::new(bounds.width * 0.81, bounds.height * 0.20), 7.5, gull_color);
            }
        });

        vec![geom]
    }
}

fn draw_soft_glow(frame: &mut Frame, center: Point, max_radius: f32, color: Color) {
    let steps = 8;
    for i in (1..=steps).rev() {
        let t = i as f32 / steps as f32;
        let radius = max_radius * t;
        let alpha = color.a * (1.0 - t * 0.75) * 0.22;
        let c = Color { a: alpha, ..color };
        frame.fill(&Path::circle(center, radius), c);
    }
}

fn draw_gull(frame: &mut Frame, center: Point, wing_span: f32, color: Color) {
    let path = Path::new(|b| {
        b.move_to(Point::new(center.x - wing_span, center.y + wing_span * 0.12));
        b.quadratic_curve_to(
            Point::new(center.x - wing_span * 0.45, center.y - wing_span * 0.36),
            center,
        );
        b.quadratic_curve_to(
            Point::new(center.x + wing_span * 0.45, center.y - wing_span * 0.36),
            Point::new(center.x + wing_span, center.y + wing_span * 0.12),
        );
    });
    frame.stroke(
        &path,
        Stroke::default()
            .with_color(color)
            .with_width(1.3),
    );
}
