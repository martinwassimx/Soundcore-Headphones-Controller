use std::borrow::Cow;

use cosmic::{
    Element,
    iced::{Length, alignment},
    widget,
};

use crate::{fl, theme};

pub fn import_string<'a, M>(
    name: Cow<'a, str>,
    text: Cow<'a, str>,
    on_input: impl Fn(String) -> M + 'static,
    on_submit: impl Fn(String) -> M + 'static,
) -> Element<'a, M>
where
    M: Clone + 'static,
{
    let submit_msg = on_submit(text.to_string());
    widget::container(
        widget::column![
            widget::row![
                widget::icon::from_name("document-open-symbolic").size(18),
                widget::text::heading(name).width(Length::Fill),
                widget::container(widget::text::caption("JSON / PROFILE"))
                    .padding([2, 8])
                    .class(theme::status_pill(false)),
            ]
            .spacing(10)
            .align_y(alignment::Vertical::Center),
            widget::row![
                widget::text_input("", text)
                    .on_input(on_input)
                    .on_submit(on_submit)
                    .width(Length::Fill),
                widget::button::custom(widget::text::body(fl!("confirm")))
                    .class(theme::primary_glow_button())
                    .padding([9, 18])
                    .on_press(submit_msg),
            ]
            .spacing(10)
            .align_y(alignment::Vertical::Center),
        ]
        .spacing(10),
    )
    .padding([16, 18])
    .width(Length::Fill)
    .class(theme::studio_panel())
    .into()
}
