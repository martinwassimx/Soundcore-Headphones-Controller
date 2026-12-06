use std::borrow::Cow;

use cosmic::{Element, iced::alignment, widget};

use crate::{device_settings::labeled_setting_row, fl};

pub struct TimeOfDayParams<
    'a,
    M,
    OnHour = fn(String) -> M,
    OnMinute = fn(String) -> M,
    OnPm = fn(bool) -> M,
> {
    pub name: Cow<'a, str>,
    pub maybe_is_pm: Option<bool>,
    pub hour_text: Cow<'a, str>,
    pub minute_text: Cow<'a, str>,
    pub on_hour_change: OnHour,
    pub on_minute_change: OnMinute,
    pub on_pm_change: OnPm,
    pub on_refresh: M,
}

pub fn time_of_day<M, OnHour, OnMinute, OnPm>(
    params: TimeOfDayParams<'_, M, OnHour, OnMinute, OnPm>,
) -> Element<'_, M>
where
    M: Clone + 'static,
    OnHour: Fn(String) -> M + Clone + 'static,
    OnMinute: Fn(String) -> M + Clone + 'static,
    OnPm: Fn(bool) -> M + Clone + Send + Sync + 'static,
{
    let TimeOfDayParams {
        name,
        maybe_is_pm,
        hour_text,
        minute_text,
        on_hour_change,
        on_minute_change,
        on_pm_change,
        on_refresh,
    } = params;
    labeled_setting_row(
        name,
        widget::row![
            widget::inline_input(fl!("hour"), hour_text)
                .width(50)
                .on_input(on_hour_change.clone())
                .on_submit({
                    let on_refresh = on_refresh.clone();
                    move |_| on_refresh.clone()
                }),
            widget::text(":"),
            widget::inline_input(fl!("minute"), minute_text)
                .width(50)
                .on_input(on_minute_change.clone())
                .on_submit(move |_| on_refresh.clone()),
            maybe_is_pm.map(|is_pm| widget::dropdown(
                vec![fl!("am"), fl!("pm")],
                Some(usize::from(is_pm)),
                move |index| on_pm_change(index == 1)
            )),
        ]
        .align_y(alignment::Vertical::Center),
    )
}
