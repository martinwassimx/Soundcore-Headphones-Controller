use std::marker::PhantomData;

use cosmic::{
    Element,
    cosmic_theme::palette::WithAlpha,
    iced::{Color, Length, Point},
    widget::{self, canvas},
};
use openscq30_lib::settings::Equalizer;

pub struct EqualizerLine<Message> {
    _message: PhantomData<Message>,
    cache: canvas::Cache,
    min: i16,
    max: i16,
    fraction_digits: i16,
    band_hz: Vec<u16>,
    values: Vec<f32>,
}

impl<Message> EqualizerLine<Message> {
    pub fn new(min: i16, max: i16, values: Vec<i16>) -> Self {
        Self {
            _message: PhantomData,
            cache: Default::default(),
            min,
            max,
            fraction_digits: 1,
            band_hz: Vec::new(),
            values: values.into_iter().map(f32::from).collect(),
        }
    }

    pub fn from_setting(setting: &Equalizer, values: Vec<i16>) -> Self {
        Self::from_setting_f32(setting, values.into_iter().map(f32::from).collect())
    }

    pub fn from_setting_f32(setting: &Equalizer, values: Vec<f32>) -> Self {
        Self {
            _message: PhantomData,
            cache: Default::default(),
            min: setting.min,
            max: setting.max,
            fraction_digits: setting.fraction_digits,
            band_hz: setting.band_hz.to_vec(),
            values,
        }
    }

    pub fn view(&self) -> Element<'_, Message> {
        widget::canvas(self)
            .width(Length::Fill)
            .height(Length::Fill)
            .into()
    }

    fn normalized_y(&self, value: f32) -> f32 {
        let range = (self.max - self.min).max(1) as f32;
        (1.0 - ((value - f32::from(self.min)) / range)).clamp(0.0, 1.0)
    }

    fn points(&self, left: f32, top: f32, width: f32, height: f32) -> Vec<Point<f32>> {
        if self.values.is_empty() {
            return Vec::new();
        }
        let denom = (self.values.len().saturating_sub(1)).max(1) as f32;
        self.values
            .iter()
            .enumerate()
            .map(|(i, v)| {
                let normalized_x = if self.values.len() == 1 {
                    0.5
                } else {
                    i as f32 / denom
                };
                let x = normalized_x * width + left;
                let y = self.normalized_y(*v) * height + top;
                Point::new(x, y)
            })
            .collect()
    }
}

fn catmull_rom_samples(points: &[Point<f32>], steps_per_segment: usize) -> Vec<Point<f32>> {
    if points.len() < 2 {
        return points.to_vec();
    }
    let mut out = Vec::with_capacity((points.len() - 1) * steps_per_segment + 1);
    for i in 0..points.len() - 1 {
        let p0 = if i == 0 { points[0] } else { points[i - 1] };
        let p1 = points[i];
        let p2 = points[i + 1];
        let p3 = if i + 2 < points.len() {
            points[i + 2]
        } else {
            points[points.len() - 1]
        };

        for s in 0..steps_per_segment {
            let t = s as f32 / steps_per_segment as f32;
            let t2 = t * t;
            let t3 = t2 * t;
            let x = 0.5
                * ((2.0 * p1.x)
                    + (-p0.x + p2.x) * t
                    + (2.0 * p0.x - 5.0 * p1.x + 4.0 * p2.x - p3.x) * t2
                    + (-p0.x + 3.0 * p1.x - 3.0 * p2.x + p3.x) * t3);
            let y = 0.5
                * ((2.0 * p1.y)
                    + (-p0.y + p2.y) * t
                    + (2.0 * p0.y - 5.0 * p1.y + 4.0 * p2.y - p3.y) * t2
                    + (-p0.y + 3.0 * p1.y - 3.0 * p2.y + p3.y) * t3);
            out.push(Point::new(x, y));
        }
    }
    if let Some(&last) = points.last() {
        out.push(last);
    }
    out
}

pub(crate) fn format_db(value: i16, fraction_digits: i16) -> String {
    let digits = fraction_digits.max(0) as u32;
    if digits == 0 {
        return value.to_string();
    }
    let sign = if value < 0 { "-" } else { "" };
    let divisor = 10i16.pow(digits);
    let integer = (value / divisor).abs();
    let decimal = (value % divisor).abs();
    format!("{sign}{integer}.{decimal:0width$}", width = digits as usize)
}

fn format_hz_short(hz: u16) -> String {
    if hz < 1000 {
        format!("{hz}")
    } else if hz.is_multiple_of(1000) {
        format!("{}k", hz / 1000)
    } else {
        format!("{:.1}k", f32::from(hz) / 1000.0)
    }
}

impl<Message> canvas::Program<Message, cosmic::Theme, cosmic::Renderer> for EqualizerLine<Message> {
    type State = ();

    fn draw(
        &self,
        _state: &Self::State,
        renderer: &cosmic::Renderer,
        theme: &cosmic::Theme,
        bounds: cosmic::iced::Rectangle,
        _cursor: cosmic::iced::core::mouse::Cursor,
    ) -> Vec<canvas::Geometry<cosmic::iced::Renderer>> {
        let equalizer_line = self.cache.draw(renderer, bounds.size(), |frame| {
            let cosmic_theme = theme.cosmic();
            let left_margin = 48.0_f32.min(frame.width() * 0.22);
            let right_margin = 16.0;
            let top_margin = 14.0;
            let bottom_margin = 24.0;
            let plot_width = (frame.width() - left_margin - right_margin).max(1.0);
            let plot_height = (frame.height() - top_margin - bottom_margin).max(1.0);

            let subtle_grid = canvas::Stroke {
                style: canvas::stroke::Style::Solid(Color::from_rgba(0.231, 0.510, 0.965, 0.14)),
                width: 1.0,
                line_cap: canvas::LineCap::Square,
                line_join: canvas::LineJoin::Bevel,
                line_dash: canvas::LineDash::default(),
            };
            let zero_stroke = canvas::Stroke {
                style: canvas::stroke::Style::Solid(Color::from_rgba(0.133, 0.827, 0.933, 0.34)),
                width: 1.25,
                line_cap: canvas::LineCap::Square,
                line_join: canvas::LineJoin::Bevel,
                line_dash: canvas::LineDash::default(),
            };
            let label_color = Color::from(cosmic_theme.on_bg_color().with_alpha(0.72));

            // Horizontal dB gridlines (max, mid-high, 0, mid-low, min)
            let mut guides = vec![
                (self.max, top_margin, false),
                (self.min, top_margin + plot_height, false),
            ];
            if self.min < 0 && self.max > 0 {
                let zero_y = self.normalized_y(0.0) * plot_height + top_margin;
                guides.push((0, zero_y, true));
                let mid_hi = self.max / 2;
                let mid_lo = self.min / 2;
                guides.push((
                    mid_hi,
                    self.normalized_y(f32::from(mid_hi)) * plot_height + top_margin,
                    false,
                ));
                guides.push((
                    mid_lo,
                    self.normalized_y(f32::from(mid_lo)) * plot_height + top_margin,
                    false,
                ));
            }

            for (db_val, y, is_zero) in guides {
                frame.stroke(
                    &canvas::Path::line(
                        Point::new(left_margin, y),
                        Point::new(left_margin + plot_width, y),
                    ),
                    if is_zero { zero_stroke } else { subtle_grid },
                );
                let label = if db_val > 0 {
                    format!("+{}", format_db(db_val, self.fraction_digits))
                } else {
                    format_db(db_val, self.fraction_digits)
                };
                frame.fill_text(canvas::Text {
                    content: label,
                    position: Point::new(left_margin - 8.0, y),
                    color: if is_zero {
                        crate::theme::CYAN_ACCENT
                    } else {
                        label_color
                    },
                    size: cosmic::iced::Pixels(10.5),
                    align_x: cosmic::iced::alignment::Horizontal::Right.into(),
                    align_y: cosmic::iced::alignment::Vertical::Center,
                    ..canvas::Text::default()
                });
            }

            let points = self.points(left_margin, top_margin, plot_width, plot_height);
            for (i, point) in points.iter().enumerate() {
                frame.stroke(
                    &canvas::Path::line(
                        Point::new(point.x, top_margin),
                        Point::new(point.x, top_margin + plot_height),
                    ),
                    subtle_grid,
                );
                if let Some(hz) = self.band_hz.get(i) {
                    frame.fill_text(canvas::Text {
                        content: format_hz_short(*hz),
                        position: Point::new(point.x, top_margin + plot_height + 13.0),
                        color: label_color,
                        size: cosmic::iced::Pixels(10.5),
                        align_x: cosmic::iced::alignment::Horizontal::Center.into(),
                        align_y: cosmic::iced::alignment::Vertical::Center,
                        ..canvas::Text::default()
                    });
                }
            }

            let zero_y = top_margin + plot_height * self.normalized_y(0.0);
            let spline = catmull_rom_samples(&points, 12);

            if spline.len() >= 2 {
                let area = canvas::Path::new(|builder| {
                    builder.move_to(Point::new(spline[0].x, zero_y));
                    for point in &spline {
                        builder.line_to(*point);
                    }
                    if let Some(last) = spline.last() {
                        builder.line_to(Point::new(last.x, zero_y));
                    }
                    builder.close();
                });

                let area_gradient = canvas::gradient::Linear::new(
                    Point::new(left_margin, top_margin),
                    Point::new(left_margin, top_margin + plot_height),
                )
                .add_stop(0.0, Color::from_rgba(0.133, 0.827, 0.933, 0.30))
                .add_stop(0.5, Color::from_rgba(0.231, 0.510, 0.965, 0.14))
                .add_stop(1.0, Color::from_rgba(0.545, 0.361, 0.965, 0.24));
                frame.fill(&area, area_gradient);

                let curve_path = canvas::Path::new(|builder| {
                    builder.move_to(spline[0]);
                    for point in &spline[1..] {
                        builder.line_to(*point);
                    }
                });

                let line_gradient = canvas::gradient::Linear::new(
                    Point::new(left_margin, 0.0),
                    Point::new(left_margin + plot_width, 0.0),
                )
                .add_stop(0.0, crate::theme::ELECTRIC_BLUE)
                .add_stop(0.5, crate::theme::CYAN_ACCENT)
                .add_stop(1.0, crate::theme::VIOLET_ACCENT);

                frame.stroke(
                    &curve_path,
                    canvas::Stroke {
                        style: canvas::stroke::Style::Solid(Color::from_rgba(
                            0.133, 0.827, 0.933, 0.24,
                        )),
                        width: 8.5,
                        line_cap: canvas::LineCap::Round,
                        line_join: canvas::LineJoin::Round,
                        line_dash: canvas::LineDash::default(),
                    },
                );
                frame.stroke(
                    &curve_path,
                    canvas::Stroke {
                        style: canvas::stroke::Style::Gradient(line_gradient.into()),
                        width: 3.0,
                        line_cap: canvas::LineCap::Round,
                        line_join: canvas::LineJoin::Round,
                        line_dash: canvas::LineDash::default(),
                    },
                );
            }

            for point in &points {
                frame.fill(
                    &canvas::Path::circle(*point, 7.0),
                    Color::from_rgba(0.133, 0.827, 0.933, 0.22),
                );
                frame.fill(
                    &canvas::Path::circle(*point, 4.2),
                    crate::theme::CYAN_ACCENT,
                );
                frame.fill(
                    &canvas::Path::circle(*point, 2.0),
                    crate::theme::TEXT_PRIMARY,
                );
            }
        });
        vec![equalizer_line]
    }
}

#[cfg(test)]
mod tests {
    use std::borrow::Cow;

    use super::*;

    #[test]
    fn format_db_handles_negative_zero_and_positive() {
        assert_eq!(format_db(-120, 1), "-12.0");
        assert_eq!(format_db(-5, 1), "-0.5");
        assert_eq!(format_db(0, 1), "0.0");
        assert_eq!(format_db(134, 1), "13.4");
        assert_eq!(format_db(5, 0), "5");
    }

    #[test]
    fn normalized_y_places_zero_accurately_for_asymmetric_range() {
        let eq = Equalizer {
            band_hz: Cow::Borrowed(&[100, 200]),
            fraction_digits: 1,
            min: -120,
            max: 134,
        };
        let line = EqualizerLine::<()>::from_setting(&eq, vec![0, 0]);
        let zero_y = line.normalized_y(0.0);
        // 0 is slightly closer to min (-120) than max (134), so normalized_y(0) > 0.5
        assert!(zero_y > 0.5 && zero_y < 0.55);
        assert!((line.normalized_y(134.0) - 0.0).abs() < f32::EPSILON);
        assert!((line.normalized_y(-120.0) - 1.0).abs() < f32::EPSILON);
    }
}
