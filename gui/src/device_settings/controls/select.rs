use std::borrow::Cow;

use cosmic::{
    Apply, Element,
    iced::{Color, Length, alignment},
    widget,
};
use openscq30_lib::settings::Select;

use crate::{device_settings::labeled_setting_row, fl, rtl, theme};

fn mode_accent(option: &str, index: usize) -> (Color, &'static str) {
    let lower = option.to_ascii_lowercase();
    if lower.contains("noise")
        || lower.contains("anc")
        || lower.contains("transport")
        || lower.contains("indoor")
        || lower.contains("outdoor")
    {
        (theme::CYAN_ACCENT, "audio-headphones-symbolic")
    } else if lower.contains("transparen") || lower.contains("vocal") || lower.contains("wind") {
        (theme::ELECTRIC_BLUE, "audio-input-microphone-symbolic")
    } else if lower.contains("normal") || lower.contains("off") {
        (theme::VIOLET_ACCENT, "audio-volume-medium-symbolic")
    } else {
        let palette = [
            theme::CYAN_ACCENT,
            theme::ELECTRIC_BLUE,
            theme::VIOLET_ACCENT,
        ];
        (palette[index % palette.len()], "audio-x-generic-symbolic")
    }
}

pub fn mode_selector_cards<'a, M>(
    name: Cow<'a, str>,
    setting: &'a Select,
    value: &str,
    on_change: impl Fn(&str) -> M + Send + Sync + Clone + 'static,
) -> Element<'a, M>
where
    M: Clone + 'static,
{
    let rtl = rtl::is_rtl();
    let tiles: Vec<Element<'a, M>> = setting
        .options
        .iter()
        .zip(setting.localized_options.iter())
        .enumerate()
        .map(|(idx, (raw_opt, label))| {
            let is_active = raw_opt == value;
            let (accent, icon_name) = mode_accent(raw_opt, idx);
            let on_change = on_change.clone();
            let raw_owned = raw_opt.to_string();

            widget::button::custom(
                widget::column![
                    rtl::dir_row(
                        vec![
                            widget::icon::from_name(icon_name).size(22).into(),
                            widget::space::horizontal().width(Length::Fill).into(),
                            widget::container(widget::text::caption(if is_active {
                                fl!("active-badge")
                            } else {
                                fl!("select-badge")
                            }))
                            .padding([2, 8])
                            .class(theme::status_pill(is_active))
                            .into(),
                        ],
                        rtl,
                    )
                    .align_y(alignment::Vertical::Center),
                    widget::text::title4(label.as_str()),
                ]
                .spacing(10)
                .align_x(rtl::align_start(rtl))
                .width(Length::Fill),
            )
            .class(theme::mode_selector_button(is_active, accent))
            .padding([14, 16])
            .width(Length::Fill)
            .on_press(on_change(&raw_owned))
            .into()
        })
        .collect();

    let count = tiles.len().max(1);
    let cols = count.min(3);
    let mut grid = widget::column![].spacing(10).width(Length::Fill);
    let mut iter = tiles.into_iter();
    loop {
        let mut row = widget::row::with_capacity(cols)
            .spacing(10)
            .width(Length::Fill);
        let mut pushed = 0;
        for tile in iter.by_ref().take(cols) {
            row = row.push(tile);
            pushed += 1;
        }
        if pushed == 0 {
            break;
        }
        for _ in pushed..cols {
            row = row.push(widget::space::horizontal().width(Length::Fill));
        }
        grid = grid.push(row);
    }

    widget::column![
        rtl::dir_row(
            vec![
                widget::text::heading(name).width(Length::Fill).into(),
                widget::container(widget::text::caption(fl!("modes-count", count = count)))
                    .padding([2, 8])
                    .class(theme::status_pill(false))
                    .into(),
            ],
            rtl,
        )
        .align_y(alignment::Vertical::Center),
        grid,
    ]
    .spacing(12)
    .apply(widget::container)
    .padding([16, 18])
    .width(Length::Fill)
    .class(theme::glass_card())
    .into()
}

pub fn select<'a, M>(
    name: Cow<'a, str>,
    setting: &'a Select,
    value: &str,
    on_change: impl Fn(&str) -> M + Send + Sync + 'static,
) -> Element<'a, M>
where
    M: Clone + 'static,
{
    let selected_index = setting.options.iter().position(|option| option == value);
    let options = setting.options.to_owned();
    labeled_setting_row(
        name,
        widget::dropdown(&setting.localized_options, selected_index, move |index| {
            on_change(&options[index])
        })
        .width(Length::Fill),
    )
}

pub fn optional_select<'a, M>(
    name: Cow<'a, str>,
    setting: &'a Select,
    value: Option<&str>,
    on_change: impl Fn(Option<&str>) -> M + Send + Sync + 'static,
) -> Element<'a, M>
where
    M: Clone + 'static,
{
    let localized_items_with_none_option = [fl!("none")]
        .into_iter()
        .chain(setting.localized_options.to_owned())
        .collect::<Vec<_>>();
    let selected_index = value
        .and_then(|value| {
            setting
                .options
                .iter()
                .position(|option| option == value)
                .map(|pos| pos + 1)
        })
        .unwrap_or_default();
    let options = setting.options.to_owned();
    labeled_setting_row(
        name,
        widget::row![
            widget::dropdown(
                localized_items_with_none_option,
                Some(selected_index),
                move |index| {
                    on_change(if index == 0 {
                        None
                    } else {
                        Some(&options[index - 1])
                    })
                },
            )
            .width(Length::Fill),
        ],
    )
}

pub fn modifiable_select<'a, M>(
    name: Cow<'a, str>,
    setting: &'a Select,
    value: Option<&str>,
    on_change: impl Fn(&str) -> M + Send + Sync + 'static,
    on_add: M,
    on_remove: M,
) -> Element<'a, M>
where
    M: Clone + 'static,
{
    let selected_index =
        value.and_then(|value| setting.options.iter().position(|option| option == value));
    let maybe_deselect_message = value.is_some().then_some(on_remove);
    let options = setting.options.to_owned();
    labeled_setting_row(
        name,
        widget::Row::with_capacity(3)
            .push(
                widget::dropdown(&setting.localized_options, selected_index, move |index| {
                    on_change(&options[index])
                })
                .width(Length::Fill),
            )
            .push_maybe(maybe_deselect_message.map(|deselect_message| {
                widget::button::icon(widget::icon::from_name("list-remove-symbolic"))
                    .on_press(deselect_message)
            }))
            .push(
                widget::button::icon(widget::icon::from_name("list-add-symbolic")).on_press(on_add),
            ),
    )
}

pub fn multi_select<'a, M>(
    _name: Cow<'a, str>,
    setting: &'a Select,
    values: &'a [Cow<'static, str>],
    on_change: impl Fn(Vec<Cow<'static, str>>) -> M + Send + Sync + Clone + 'static,
) -> Vec<widget::list::ListButton<'a, M>>
where
    M: Clone + 'static,
{
    setting
        .options
        .iter()
        .zip(setting.localized_options.iter())
        .map(|(option, localized_option)| {
            let option = option.clone();
            let values = values.to_vec();
            let on_change = on_change.clone();
            widget::settings::item::builder(localized_option.to_owned()).toggler(
                values.contains(&option),
                move |is_checked| {
                    if !is_checked {
                        on_change(values.iter().filter(|o| **o != option).cloned().collect())
                    } else {
                        on_change(values.iter().chain([&option]).cloned().collect())
                    }
                },
            )
        })
        .collect()
}

pub fn multi_select_with_remove<'a, M>(
    _name: Cow<'a, str>,
    setting: &'a Select,
    values: &'a [Cow<'static, str>],
    on_change: impl Fn(Vec<Cow<'static, str>>) -> M + Send + Sync + Clone + 'static,
    on_remove: impl Fn(Cow<'static, str>) -> M,
) -> Vec<widget::list::ListButton<'a, M>>
where
    M: Clone + 'static,
{
    setting
        .options
        .iter()
        .zip(setting.localized_options.iter())
        .map(|(option, localized_option)| {
            let option = option.clone();
            let values = values.to_owned();
            let is_checked = values.contains(&option);
            let on_change = on_change.clone();

            let remove_message = on_remove(option.clone());
            let on_toggle = move |is_checked: bool| {
                if !is_checked {
                    on_change(values.iter().filter(|o| **o != option).cloned().collect())
                } else {
                    on_change(
                        values
                            .iter()
                            .chain(std::iter::once(&option))
                            .cloned()
                            .collect(),
                    )
                }
            };

            let toggle_message = on_toggle(!is_checked);
            cosmic::widget::list::button(
                widget::settings::item::builder(localized_option.to_owned()).control(
                    widget::row::with_capacity(2)
                        .spacing(8)
                        .align_y(alignment::Vertical::Center)
                        .push_maybe((!is_checked).then(|| {
                            widget::button::icon(widget::icon::from_name("list-remove-symbolic"))
                                .class(cosmic::theme::Button::Destructive)
                                .label(fl!("remove"))
                                .on_press(remove_message)
                        }))
                        .push(
                            widget::toggler(is_checked)
                                .width(Length::Shrink)
                                .on_toggle(on_toggle),
                        ),
                ),
            )
            .on_press(toggle_message)
        })
        .collect()
}
