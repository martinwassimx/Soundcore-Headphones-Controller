use std::borrow::Cow;

use cosmic::{
    Element,
    iced::{Length, alignment, core::text::Wrapping},
    widget,
};

use crate::theme;

pub fn information<'a, M>(name: Cow<'a, str>, text: Cow<'a, str>, on_copy: M) -> Element<'a, M>
where
    M: Clone + 'static,
{
    widget::container(
        widget::row![
            widget::column![
                widget::text::caption(name),
                widget::text::title4(text).wrapping(Wrapping::WordOrGlyph),
            ]
            .spacing(4)
            .width(Length::Fill),
            widget::button::icon(widget::icon::from_name("edit-copy-symbolic"))
                .extra_small()
                .on_press(on_copy),
        ]
        .spacing(12)
        .align_y(alignment::Vertical::Center),
    )
    .padding([14, 18])
    .width(Length::Fill)
    .class(theme::glass_card())
    .into()
}
