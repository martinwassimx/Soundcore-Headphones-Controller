use std::sync::Arc;

use cosmic::{
    Theme,
    cosmic_theme::{ThemeBuilder, palette::Srgb},
    iced::{Background, Border, Color, Shadow, Vector, widget::container},
    style, widget,
};

pub const ELECTRIC_BLUE: Color = Color::from_rgb(0.231, 0.510, 0.965);
pub const CYAN_ACCENT: Color = Color::from_rgb(0.133, 0.827, 0.933);
pub const TEXT_PRIMARY: Color = Color::from_rgb(0.945, 0.965, 1.0);

pub fn brand_dark_theme() -> Theme {
    let builder = ThemeBuilder::dark()
        .bg_color(Srgb::new(0.027, 0.051, 0.102).into())
        .primary_container_bg(Srgb::new(0.055, 0.102, 0.200).into())
        .accent(Srgb::new(0.231, 0.510, 0.965));
    Theme::custom(Arc::new(builder.build()))
}

pub fn hero_banner<'a>() -> style::Container<'a> {
    style::Container::custom(|theme| {
        let is_dark = theme.cosmic().is_dark;
        container::Style {
            background: Some(Background::Color(if is_dark {
                Color::from_rgba(0.051, 0.110, 0.235, 0.94)
            } else {
                Color::from_rgba(0.910, 0.949, 1.0, 0.96)
            })),
            text_color: if is_dark { Some(TEXT_PRIMARY) } else { None },
            icon_color: None,
            border: Border {
                color: Color::from_rgba(0.231, 0.510, 0.965, 0.45),
                width: 1.5,
                radius: 16.0.into(),
            },
            shadow: Shadow {
                color: Color::from_rgba(0.133, 0.827, 0.933, if is_dark { 0.16 } else { 0.10 }),
                offset: Vector::new(0.0, 4.0),
                blur_radius: 20.0,
            },
            snap: true,
        }
    })
}

pub fn glass_card<'a>() -> style::Container<'a> {
    style::Container::custom(|theme| {
        let is_dark = theme.cosmic().is_dark;
        container::Style {
            background: Some(Background::Color(if is_dark {
                Color::from_rgba(0.063, 0.118, 0.227, 0.86)
            } else {
                Color::from_rgba(0.953, 0.973, 1.0, 0.94)
            })),
            text_color: if is_dark { Some(TEXT_PRIMARY) } else { None },
            icon_color: None,
            border: Border {
                color: Color::from_rgba(0.231, 0.510, 0.965, if is_dark { 0.30 } else { 0.25 }),
                width: 1.0,
                radius: 14.0.into(),
            },
            shadow: Shadow {
                color: Color::from_rgba(0.020, 0.050, 0.140, if is_dark { 0.35 } else { 0.12 }),
                offset: Vector::new(0.0, 4.0),
                blur_radius: 14.0,
            },
            snap: true,
        }
    })
}

pub fn status_pill<'a>(active: bool) -> style::Container<'a> {
    style::Container::custom(move |theme| {
        let is_dark = theme.cosmic().is_dark;
        let (bg, border_color, text) = if active {
            (
                Color::from_rgba(0.133, 0.827, 0.933, if is_dark { 0.16 } else { 0.14 }),
                Color::from_rgba(0.133, 0.827, 0.933, 0.60),
                if is_dark {
                    CYAN_ACCENT
                } else {
                    Color::from_rgb(0.020, 0.450, 0.560)
                },
            )
        } else {
            (
                Color::from_rgba(0.231, 0.510, 0.965, if is_dark { 0.14 } else { 0.10 }),
                Color::from_rgba(0.231, 0.510, 0.965, 0.42),
                if is_dark {
                    Color::from_rgb(0.576, 0.773, 0.992)
                } else {
                    Color::from_rgb(0.114, 0.306, 0.847)
                },
            )
        };
        container::Style {
            background: Some(Background::Color(bg)),
            text_color: Some(text),
            icon_color: None,
            border: Border {
                color: border_color,
                width: 1.0,
                radius: 999.0.into(),
            },
            shadow: Shadow::default(),
            snap: true,
        }
    })
}

fn make_product_card_style(
    theme: &Theme,
    bg_dark: Color,
    bg_light: Color,
    border_color: Color,
    shadow_offset: Vector,
) -> widget::button::Style {
    let is_dark = theme.cosmic().is_dark;
    widget::button::Style {
        shadow_offset,
        background: Some(Background::Color(if is_dark { bg_dark } else { bg_light })),
        text_color: Some(if is_dark {
            TEXT_PRIMARY
        } else {
            Color::from_rgb(0.067, 0.110, 0.220)
        }),
        icon_color: Some(if is_dark { CYAN_ACCENT } else { ELECTRIC_BLUE }),
        border_radius: 14.0.into(),
        border_width: 1.25,
        border_color,
        ..Default::default()
    }
}

pub fn product_card_button() -> widget::button::ButtonClass {
    widget::button::ButtonClass::Custom {
        active: Box::new(|_focused, theme| {
            make_product_card_style(
                theme,
                Color::from_rgba(0.063, 0.118, 0.227, 0.86),
                Color::from_rgba(0.953, 0.973, 1.0, 0.94),
                Color::from_rgba(0.231, 0.510, 0.965, 0.32),
                Vector::new(0.0, 2.0),
            )
        }),
        hovered: Box::new(|_focused, theme| {
            make_product_card_style(
                theme,
                Color::from_rgba(0.090, 0.173, 0.333, 0.96),
                Color::from_rgba(0.902, 0.945, 1.0, 0.98),
                Color::from_rgba(0.133, 0.827, 0.933, 0.85),
                Vector::new(0.0, 4.0),
            )
        }),
        pressed: Box::new(|_focused, theme| {
            make_product_card_style(
                theme,
                Color::from_rgba(0.047, 0.102, 0.212, 0.98),
                Color::from_rgba(0.843, 0.906, 1.0, 0.98),
                ELECTRIC_BLUE,
                Vector::new(0.0, 1.0),
            )
        }),
        disabled: Box::new(|theme| {
            make_product_card_style(
                theme,
                Color::from_rgba(0.063, 0.118, 0.227, 0.45),
                Color::from_rgba(0.953, 0.973, 1.0, 0.55),
                Color::from_rgba(0.231, 0.510, 0.965, 0.15),
                Vector::new(0.0, 0.0),
            )
        }),
    }
}

fn make_glow_button_style(
    bg: Color,
    border_color: Color,
    shadow_offset: Vector,
    text_alpha: f32,
) -> widget::button::Style {
    widget::button::Style {
        shadow_offset,
        background: Some(Background::Color(bg)),
        text_color: Some(Color::from_rgba(1.0, 1.0, 1.0, text_alpha)),
        icon_color: Some(Color::from_rgba(1.0, 1.0, 1.0, text_alpha)),
        border_radius: 10.0.into(),
        border_width: 1.0,
        border_color,
        ..Default::default()
    }
}

pub fn primary_glow_button() -> widget::button::ButtonClass {
    widget::button::ButtonClass::Custom {
        active: Box::new(|_focused, _theme| {
            make_glow_button_style(
                ELECTRIC_BLUE,
                Color::from_rgba(0.404, 0.910, 0.976, 0.55),
                Vector::new(0.0, 2.0),
                1.0,
            )
        }),
        hovered: Box::new(|_focused, _theme| {
            make_glow_button_style(
                Color::from_rgb(0.286, 0.569, 1.0),
                CYAN_ACCENT,
                Vector::new(0.0, 3.0),
                1.0,
            )
        }),
        pressed: Box::new(|_focused, _theme| {
            make_glow_button_style(
                Color::from_rgb(0.145, 0.388, 0.922),
                ELECTRIC_BLUE,
                Vector::new(0.0, 1.0),
                1.0,
            )
        }),
        disabled: Box::new(|_theme| {
            make_glow_button_style(
                Color::from_rgba(0.231, 0.510, 0.965, 0.35),
                Color::from_rgba(0.231, 0.510, 0.965, 0.2),
                Vector::new(0.0, 0.0),
                0.6,
            )
        }),
    }
}
