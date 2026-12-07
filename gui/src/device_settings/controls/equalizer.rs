use cosmic::{
    Element,
    iced::{Length, alignment},
    widget,
};
use openscq30_lib::settings::Equalizer;

use crate::{fl, theme};

fn format_hz_badge(hz: u16) -> String {
    if hz < 1000 {
        format!("{hz} Hz")
    } else if hz.is_multiple_of(1000) {
        format!("{} kHz", hz / 1000)
    } else {
        format!("{:.1} kHz", f32::from(hz) / 1000.0)
    }
}

pub fn studio_equalizer_bands<'a, M>(
    setting: &'a Equalizer,
    value: &'a [i16],
    on_change: impl Fn(u8, i16) -> M + 'static + Clone,
) -> Element<'a, M>
where
    M: Clone + 'static,
{
    let channels = setting
        .band_hz
        .iter()
        .copied()
        .enumerate()
        .map(move |(i, hz)| {
            let current = value
                .get(i)
                .copied()
                .unwrap_or((setting.min + setting.max) / 2);
            let db_str = crate::equalizer_line::format_db(current, setting.fraction_digits);
            let db_label = if current > 0 {
                format!("+{db_str}")
            } else {
                db_str
            };
            let badge_color = if current > 0 {
                theme::CYAN_ACCENT
            } else if current < 0 {
                theme::VIOLET_ACCENT
            } else {
                theme::ELECTRIC_BLUE
            };

            let dec_val = (current - 1).max(setting.min);
            let inc_val = (current + 1).min(setting.max);

            let on_slide = {
                let on_change = on_change.clone();
                move |band_value| on_change(i as u8, band_value)
            };

            let fader =
                cosmic::iced::widget::vertical_slider(setting.min..=setting.max, current, on_slide)
                    .height(Length::Fixed(164.0))
                    .width(28.0);

            let dec_msg = on_change(i as u8, dec_val);
            let inc_msg = on_change(i as u8, inc_val);

            widget::container(
                widget::column![
                    widget::container(widget::text::caption(db_label))
                        .padding([2, 8])
                        .class(theme::accent_pill(badge_color)),
                    fader,
                    widget::row![
                        widget::button::icon(widget::icon::from_name("list-remove-symbolic"))
                            .extra_small()
                            .on_press_maybe((current > setting.min).then_some(dec_msg)),
                        widget::button::icon(widget::icon::from_name("list-add-symbolic"))
                            .extra_small()
                            .on_press_maybe((current < setting.max).then_some(inc_msg)),
                    ]
                    .spacing(4)
                    .align_y(alignment::Vertical::Center),
                    widget::text::caption(format_hz_badge(hz)),
                ]
                .spacing(8)
                .align_x(alignment::Horizontal::Center),
            )
            .padding([12, 8])
            .width(Length::Fill)
            .class(theme::glass_card())
            .into()
        })
        .collect::<Vec<Element<'a, M>>>();

    let header = widget::row![
        widget::text::caption(fl!(
            "hz",
            hz = setting.band_hz.first().copied().unwrap_or(100)
        ))
        .width(Length::Fill),
        widget::text::caption(format!(
            "{} .. +{} dB",
            crate::equalizer_line::format_db(setting.min, setting.fraction_digits),
            crate::equalizer_line::format_db(setting.max, setting.fraction_digits),
        )),
    ];

    widget::container(
        widget::column![header, widget::row(channels).spacing(8).width(Length::Fill)]
            .spacing(12)
            .width(Length::Fill),
    )
    .padding(16)
    .width(Length::Fill)
    .class(theme::studio_panel())
    .into()
}
