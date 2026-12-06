use std::marker::PhantomData;

use cosmic::{
    Element,
    cosmic_theme::palette::WithAlpha,
    iced::{Length, Point},
    widget::{self, canvas},
};
use itertools::Itertools;
use openscq30_lib::settings::Equalizer;

pub struct EqualizerLine<Message> {
    _message: PhantomData<Message>,
    cache: canvas::Cache,
    min: i16,
    max: i16,
    fraction_digits: i16,
    band_hz: Vec<u16>,
    values: Vec<i16>,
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
            values,
        }
    }

    pub fn from_setting(setting: &Equalizer, values: Vec<i16>) -> Self {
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

    fn normalized_y(&self, value: i16) -> f32 {
        let range = (self.max - self.min).max(1) as f32;
        1f32 - ((value - self.min) as f32 / range)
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
        hz.to_string()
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
            let theme = theme.cosmic();
            let left_margin = 44.0_f32.min(frame.width() * 0.25);
            let right_margin = 10.0;
            let top_margin = 10.0;
            let bottom_margin = 20.0;
            let plot_width = (frame.width() - left_margin - right_margin).max(1.0);
            let plot_height = (frame.height() - top_margin - bottom_margin).max(1.0);

            let guide_stroke = canvas::Stroke {
                style: canvas::stroke::Style::Solid(theme.on_bg_color().with_alpha(0.25).into()),
                width: 1.0,
                line_cap: canvas::LineCap::Square,
                line_join: canvas::LineJoin::Bevel,
                line_dash: canvas::LineDash::default(),
            };

            let label_color = cosmic::iced::Color::from(theme.on_bg_color().with_alpha(0.7));

            // Top (max), optional 0 dB, and bottom (min) guides with dynamic labels
            let mut guides = vec![(self.max, top_margin), (self.min, top_margin + plot_height)];
            if self.min < 0 && self.max > 0 {
                let zero_y = self.normalized_y(0) * plot_height + top_margin;
                guides.push((0, zero_y));
            }
            for (db_val, y) in guides {
                frame.stroke(
                    &canvas::Path::line(
                        Point::new(left_margin, y),
                        Point::new(left_margin + plot_width, y),
                    ),
                    guide_stroke,
                );
                frame.fill_text(canvas::Text {
                    content: format_db(db_val, self.fraction_digits),
                    position: Point::new(left_margin - 6.0, y),
                    color: label_color,
                    size: cosmic::iced::Pixels(10.0),
                    align_x: cosmic::iced::alignment::Horizontal::Right.into(),
                    align_y: cosmic::iced::alignment::Vertical::Center,
                    ..canvas::Text::default()
                });
            }

            let points = self.points(left_margin, top_margin, plot_width, plot_height);
            for (i, point) in points.iter().enumerate() {
                if let Some(hz) = self.band_hz.get(i) {
                    frame.fill_text(canvas::Text {
                        content: format_hz_short(*hz),
                        position: Point::new(point.x, top_margin + plot_height + 12.0),
                        color: label_color,
                        size: cosmic::iced::Pixels(10.0),
                        align_x: cosmic::iced::alignment::Horizontal::Center.into(),
                        align_y: cosmic::iced::alignment::Vertical::Center,
                        ..canvas::Text::default()
                    });
                }
            }

            let line_color = crate::theme::CYAN_ACCENT;
            let glow_color = cosmic::iced::Color::from_rgba(0.231, 0.510, 0.965, 0.30);
            let fill_color = cosmic::iced::Color::from_rgba(0.133, 0.827, 0.933, 0.13);
            let zero_y = top_margin + plot_height * self.normalized_y(0);

            if points.len() >= 2 {
                let area = canvas::Path::new(|builder| {
                    builder.move_to(Point::new(points[0].x, zero_y));
                    for point in &points {
                        builder.line_to(*point);
                    }
                    if let Some(last) = points.last() {
                        builder.line_to(Point::new(last.x, zero_y));
                    }
                    builder.close();
                });
                frame.fill(&area, fill_color);
            }

            for (left, right) in points.iter().tuple_windows() {
                frame.stroke(
                    &canvas::Path::line(*left, *right),
                    canvas::Stroke {
                        style: canvas::stroke::Style::Solid(glow_color),
                        width: 6.5,
                        line_cap: canvas::LineCap::Round,
                        line_join: canvas::LineJoin::Round,
                        line_dash: canvas::LineDash::default(),
                    },
                );
                frame.stroke(
                    &canvas::Path::line(*left, *right),
                    canvas::Stroke {
                        style: canvas::stroke::Style::Solid(line_color),
                        width: 2.5,
                        line_cap: canvas::LineCap::Round,
                        line_join: canvas::LineJoin::Round,
                        line_dash: canvas::LineDash::default(),
                    },
                );
            }
            for point in &points {
                frame.fill(&canvas::Path::circle(*point, 5.5), glow_color);
                frame.fill(&canvas::Path::circle(*point, 3.2), line_color);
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
        let zero_y = line.normalized_y(0);
        // 0 is slightly closer to min (-120) than max (134), so normalized_y(0) > 0.5
        assert!(zero_y > 0.5 && zero_y < 0.55);
        assert!((line.normalized_y(134) - 0.0).abs() < f32::EPSILON);
        assert!((line.normalized_y(-120) - 1.0).abs() < f32::EPSILON);
    }
}
