use std::sync::Arc;

use cosmic::{
    Theme,
    cosmic_theme::{ThemeBuilder, palette::Srgb},
    iced::{
        Background, Border, Color, Degrees, Gradient, Shadow, Vector, gradient::Linear,
        widget::container,
    },
    style, widget,
};

// ============================================================================
// Ma Controller Design System — Color, Radius & Spacing Tokens
// ============================================================================
#[allow(dead_code)]
pub const BG_VOID: Color = Color::from_rgb(0.024, 0.043, 0.086); // #060B16
#[allow(dead_code)]
pub const BG_SECONDARY: Color = Color::from_rgb(0.039, 0.071, 0.141); // #0A1224
#[allow(dead_code)]
pub const SURFACE_CARD: Color = Color::from_rgb(0.063, 0.110, 0.204); // #101C34
#[allow(dead_code)]
pub const SURFACE_ELEVATED: Color = Color::from_rgb(0.086, 0.145, 0.255); // #162541

pub const ELECTRIC_BLUE: Color = Color::from_rgb(0.231, 0.510, 0.965); // #3B82F6
pub const CYAN_ACCENT: Color = Color::from_rgb(0.133, 0.827, 0.933); // #22D3EE
pub const VIOLET_ACCENT: Color = Color::from_rgb(0.545, 0.361, 0.965); // #8B5CF6
#[allow(dead_code)]
pub const SUCCESS_GREEN: Color = Color::from_rgb(0.063, 0.725, 0.506); // #10B981

pub const TEXT_PRIMARY: Color = Color::from_rgb(0.957, 0.969, 1.0); // #F4F7FF
pub const TEXT_SECONDARY: Color = Color::from_rgb(0.647, 0.706, 0.800); // #A5B4CC

pub const RADIUS_SM: f32 = 10.0;
pub const RADIUS_MD: f32 = 14.0;
pub const RADIUS_LG: f32 = 18.0;
pub const RADIUS_PILL: f32 = 999.0;

pub fn brand_dark_theme() -> Theme {
    let builder = ThemeBuilder::dark()
        .bg_color(Srgb::new(0.024, 0.043, 0.086).into())
        .primary_container_bg(Srgb::new(0.055, 0.102, 0.200).into())
        .accent(Srgb::new(0.231, 0.510, 0.965));
    Theme::custom(Arc::new(builder.build()))
}

fn linear_gradient(angle_deg: f32, start: Color, end: Color) -> Background {
    Background::Gradient(Gradient::Linear(
        Linear::new(Degrees(angle_deg))
            .add_stop(0.0, start)
            .add_stop(1.0, end),
    ))
}

pub fn hero_banner<'a>() -> style::Container<'a> {
    style::Container::custom(|theme| {
        let is_dark = theme.cosmic().is_dark;
        let bg = if is_dark {
            linear_gradient(
                135.0,
                Color::from_rgba(0.047, 0.094, 0.200, 0.96),
                Color::from_rgba(0.075, 0.153, 0.310, 0.94),
            )
        } else {
            linear_gradient(
                135.0,
                Color::from_rgba(0.910, 0.949, 1.0, 0.98),
                Color::from_rgba(0.855, 0.918, 1.0, 0.96),
            )
        };
        container::Style {
            background: Some(bg),
            text_color: if is_dark { Some(TEXT_PRIMARY) } else { None },
            icon_color: None,
            border: Border {
                color: Color::from_rgba(0.231, 0.510, 0.965, if is_dark { 0.42 } else { 0.32 }),
                width: 1.25,
                radius: RADIUS_LG.into(),
            },
            shadow: Shadow {
                color: Color::from_rgba(0.133, 0.827, 0.933, if is_dark { 0.14 } else { 0.08 }),
                offset: Vector::new(0.0, 6.0),
                blur_radius: 24.0,
            },
            snap: true,
        }
    })
}

pub fn showcase_card<'a>() -> style::Container<'a> {
    style::Container::custom(|theme| {
        let is_dark = theme.cosmic().is_dark;
        let bg = if is_dark {
            linear_gradient(
                145.0,
                Color::from_rgba(0.055, 0.110, 0.227, 0.97),
                Color::from_rgba(0.094, 0.169, 0.337, 0.92),
            )
        } else {
            linear_gradient(
                145.0,
                Color::from_rgba(0.937, 0.965, 1.0, 0.98),
                Color::from_rgba(0.882, 0.933, 1.0, 0.96),
            )
        };
        container::Style {
            background: Some(bg),
            text_color: if is_dark { Some(TEXT_PRIMARY) } else { None },
            icon_color: None,
            border: Border {
                color: Color::from_rgba(0.133, 0.827, 0.933, if is_dark { 0.45 } else { 0.35 }),
                width: 1.5,
                radius: RADIUS_LG.into(),
            },
            shadow: Shadow {
                color: Color::from_rgba(0.039, 0.090, 0.220, if is_dark { 0.45 } else { 0.14 }),
                offset: Vector::new(0.0, 8.0),
                blur_radius: 28.0,
            },
            snap: true,
        }
    })
}

pub fn studio_panel<'a>() -> style::Container<'a> {
    style::Container::custom(|theme| {
        let is_dark = theme.cosmic().is_dark;
        container::Style {
            background: Some(Background::Color(if is_dark {
                Color::from_rgba(0.035, 0.067, 0.137, 0.96)
            } else {
                Color::from_rgba(0.945, 0.969, 1.0, 0.98)
            })),
            text_color: if is_dark { Some(TEXT_PRIMARY) } else { None },
            icon_color: None,
            border: Border {
                color: Color::from_rgba(0.231, 0.510, 0.965, if is_dark { 0.32 } else { 0.24 }),
                width: 1.25,
                radius: RADIUS_MD.into(),
            },
            shadow: Shadow {
                color: Color::from_rgba(0.012, 0.027, 0.075, if is_dark { 0.45 } else { 0.10 }),
                offset: Vector::new(0.0, 4.0),
                blur_radius: 18.0,
            },
            snap: true,
        }
    })
}

pub fn product_stage<'a>() -> style::Container<'a> {
    style::Container::custom(|theme| {
        let is_dark = theme.cosmic().is_dark;
        let bg = if is_dark {
            linear_gradient(
                160.0,
                Color::from_rgba(0.075, 0.149, 0.298, 0.72),
                Color::from_rgba(0.039, 0.078, 0.165, 0.88),
            )
        } else {
            linear_gradient(
                160.0,
                Color::from_rgba(0.894, 0.937, 1.0, 0.95),
                Color::from_rgba(0.953, 0.973, 1.0, 0.98),
            )
        };
        container::Style {
            background: Some(bg),
            text_color: if is_dark { Some(TEXT_PRIMARY) } else { None },
            icon_color: None,
            border: Border {
                color: Color::from_rgba(0.231, 0.510, 0.965, if is_dark { 0.25 } else { 0.20 }),
                width: 1.0,
                radius: RADIUS_MD.into(),
            },
            shadow: Shadow::default(),
            snap: true,
        }
    })
}

pub fn glass_card<'a>() -> style::Container<'a> {
    style::Container::custom(|theme| {
        let is_dark = theme.cosmic().is_dark;
        container::Style {
            background: Some(Background::Color(if is_dark {
                Color::from_rgba(0.063, 0.114, 0.216, 0.88)
            } else {
                Color::from_rgba(0.953, 0.973, 1.0, 0.95)
            })),
            text_color: if is_dark { Some(TEXT_PRIMARY) } else { None },
            icon_color: None,
            border: Border {
                color: Color::from_rgba(0.231, 0.510, 0.965, if is_dark { 0.28 } else { 0.22 }),
                width: 1.0,
                radius: RADIUS_MD.into(),
            },
            shadow: Shadow {
                color: Color::from_rgba(0.020, 0.047, 0.125, if is_dark { 0.35 } else { 0.10 }),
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
                Color::from_rgba(0.133, 0.827, 0.933, if is_dark { 0.18 } else { 0.14 }),
                Color::from_rgba(0.133, 0.827, 0.933, 0.65),
                if is_dark {
                    CYAN_ACCENT
                } else {
                    Color::from_rgb(0.020, 0.450, 0.560)
                },
            )
        } else {
            (
                Color::from_rgba(0.231, 0.510, 0.965, if is_dark { 0.14 } else { 0.10 }),
                Color::from_rgba(0.231, 0.510, 0.965, 0.40),
                if is_dark {
                    Color::from_rgb(0.647, 0.796, 0.996)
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
                radius: RADIUS_PILL.into(),
            },
            shadow: Shadow::default(),
            snap: true,
        }
    })
}

pub fn accent_pill<'a>(accent: Color) -> style::Container<'a> {
    style::Container::custom(move |theme| {
        let is_dark = theme.cosmic().is_dark;
        container::Style {
            background: Some(Background::Color(Color {
                a: if is_dark { 0.16 } else { 0.12 },
                ..accent
            })),
            text_color: Some(if is_dark {
                accent
            } else {
                Color::from_rgb(0.08, 0.22, 0.55)
            }),
            icon_color: None,
            border: Border {
                color: Color { a: 0.55, ..accent },
                width: 1.0,
                radius: RADIUS_PILL.into(),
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
        border_radius: RADIUS_MD.into(),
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
                Color::from_rgba(0.063, 0.114, 0.220, 0.88),
                Color::from_rgba(0.953, 0.973, 1.0, 0.95),
                Color::from_rgba(0.231, 0.510, 0.965, 0.30),
                Vector::new(0.0, 2.0),
            )
        }),
        hovered: Box::new(|_focused, theme| {
            make_product_card_style(
                theme,
                Color::from_rgba(0.094, 0.176, 0.341, 0.96),
                Color::from_rgba(0.902, 0.945, 1.0, 0.98),
                Color::from_rgba(0.133, 0.827, 0.933, 0.88),
                Vector::new(0.0, 5.0),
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

pub fn mode_selector_button(active: bool, accent: Color) -> widget::button::ButtonClass {
    widget::button::ButtonClass::Custom {
        active: Box::new(move |_focused, theme| {
            let is_dark = theme.cosmic().is_dark;
            let (bg, border, bw) = if active {
                (
                    Color {
                        a: if is_dark { 0.22 } else { 0.16 },
                        ..accent
                    },
                    accent,
                    1.75,
                )
            } else {
                (
                    if is_dark {
                        Color::from_rgba(0.063, 0.114, 0.220, 0.86)
                    } else {
                        Color::from_rgba(0.953, 0.973, 1.0, 0.95)
                    },
                    Color::from_rgba(0.231, 0.510, 0.965, 0.28),
                    1.0,
                )
            };
            widget::button::Style {
                shadow_offset: if active {
                    Vector::new(0.0, 4.0)
                } else {
                    Vector::new(0.0, 1.0)
                },
                background: Some(Background::Color(bg)),
                text_color: Some(if is_dark {
                    TEXT_PRIMARY
                } else {
                    Color::from_rgb(0.067, 0.110, 0.220)
                }),
                icon_color: Some(if active { accent } else { ELECTRIC_BLUE }),
                border_radius: RADIUS_MD.into(),
                border_width: bw,
                border_color: border,
                ..Default::default()
            }
        }),
        hovered: Box::new(move |_focused, theme| {
            let is_dark = theme.cosmic().is_dark;
            widget::button::Style {
                shadow_offset: Vector::new(0.0, 4.0),
                background: Some(Background::Color(Color {
                    a: if active {
                        0.28
                    } else if is_dark {
                        0.12
                    } else {
                        0.08
                    },
                    ..accent
                })),
                text_color: Some(if is_dark {
                    TEXT_PRIMARY
                } else {
                    Color::from_rgb(0.067, 0.110, 0.220)
                }),
                icon_color: Some(accent),
                border_radius: RADIUS_MD.into(),
                border_width: if active { 2.0 } else { 1.25 },
                border_color: accent,
                ..Default::default()
            }
        }),
        pressed: Box::new(move |_focused, theme| {
            let is_dark = theme.cosmic().is_dark;
            widget::button::Style {
                shadow_offset: Vector::new(0.0, 1.0),
                background: Some(Background::Color(Color { a: 0.30, ..accent })),
                text_color: Some(if is_dark {
                    TEXT_PRIMARY
                } else {
                    Color::from_rgb(0.067, 0.110, 0.220)
                }),
                icon_color: Some(accent),
                border_radius: RADIUS_MD.into(),
                border_width: 1.75,
                border_color: accent,
                ..Default::default()
            }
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

pub fn category_chip_button(active: bool) -> widget::button::ButtonClass {
    widget::button::ButtonClass::Custom {
        active: Box::new(move |_focused, theme| {
            let is_dark = theme.cosmic().is_dark;
            widget::button::Style {
                shadow_offset: Vector::new(0.0, 0.0),
                background: Some(Background::Color(if active {
                    Color::from_rgba(0.231, 0.510, 0.965, if is_dark { 0.28 } else { 0.18 })
                } else if is_dark {
                    Color::from_rgba(0.063, 0.114, 0.220, 0.72)
                } else {
                    Color::from_rgba(0.945, 0.969, 1.0, 0.92)
                })),
                text_color: Some(if active {
                    if is_dark { CYAN_ACCENT } else { ELECTRIC_BLUE }
                } else if is_dark {
                    TEXT_SECONDARY
                } else {
                    Color::from_rgb(0.18, 0.25, 0.40)
                }),
                border_radius: RADIUS_PILL.into(),
                border_width: if active { 1.5 } else { 1.0 },
                border_color: if active {
                    CYAN_ACCENT
                } else {
                    Color::from_rgba(0.231, 0.510, 0.965, 0.28)
                },
                ..Default::default()
            }
        }),
        hovered: Box::new(move |_focused, theme| {
            let is_dark = theme.cosmic().is_dark;
            widget::button::Style {
                shadow_offset: Vector::new(0.0, 1.0),
                background: Some(Background::Color(Color::from_rgba(
                    0.231,
                    0.510,
                    0.965,
                    if is_dark { 0.24 } else { 0.16 },
                ))),
                text_color: Some(if is_dark { TEXT_PRIMARY } else { ELECTRIC_BLUE }),
                border_radius: RADIUS_PILL.into(),
                border_width: 1.25,
                border_color: Color::from_rgba(0.133, 0.827, 0.933, 0.75),
                ..Default::default()
            }
        }),
        pressed: Box::new(move |_focused, _theme| widget::button::Style {
            shadow_offset: Vector::new(0.0, 0.0),
            background: Some(Background::Color(Color::from_rgba(
                0.231, 0.510, 0.965, 0.34,
            ))),
            text_color: Some(TEXT_PRIMARY),
            border_radius: RADIUS_PILL.into(),
            border_width: 1.5,
            border_color: ELECTRIC_BLUE,
            ..Default::default()
        }),
        disabled: Box::new(|_theme| widget::button::Style::default()),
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
        border_radius: RADIUS_SM.into(),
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
