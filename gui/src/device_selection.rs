use std::{iter, sync::Arc};

use cosmic::{
    Apply, Element, Task,
    iced::{Length, alignment},
    widget,
};
use openscq30_i18n::Translate;
use openscq30_lib::{OpenSCQ30Session, storage::PairedDevice};

use crate::{fl, handle_soft_error, icons, product_catalog, theme, utils::coalesce_result};

pub struct DeviceSelectionModel {
    paired_devices: Vec<PairedDevice>,
    is_loaded: bool,
}

#[derive(Debug, Clone)]
pub enum Message {
    ConnectToDevice(usize),
    RemoveDevice(usize),
    AddDevice,
    SetPairedDevices(Vec<PairedDevice>),
    Warning(String),
}

pub enum Action {
    ConnectToDevice(PairedDevice),
    RemoveDevice(PairedDevice),
    AddDevice,
    None,
    Warning(String),
}

impl DeviceSelectionModel {
    pub fn new(session: Arc<OpenSCQ30Session>) -> (Self, Task<Message>) {
        let model = Self {
            paired_devices: Vec::new(),
            is_loaded: false,
        };
        (model, Self::refresh_paired_devices(session))
    }

    pub fn refresh_paired_devices(session: Arc<OpenSCQ30Session>) -> Task<Message> {
        Task::future(async move {
            Ok(Message::SetPairedDevices(
                session
                    .paired_devices()
                    .await
                    .map_err(handle_soft_error!())?,
            ))
        })
        .map(coalesce_result)
    }

    pub fn view(&self) -> Element<'_, Message> {
        let hero_header = widget::container(
            widget::row![
                widget::icon::icon(icons::openscq30()).size(48),
                widget::column![
                    widget::text::title2(fl!("openscq30")),
                    widget::text::caption(format!(
                        "Ma Soundcore Headphones Controller • {}",
                        fl!("select-device")
                    )),
                ]
                .spacing(2)
                .width(Length::Fill),
                widget::button::custom(
                    widget::row![
                        widget::icon::from_name("list-add-symbolic").size(16),
                        widget::text::body(fl!("add-device")),
                    ]
                    .spacing(8)
                    .align_y(alignment::Vertical::Center),
                )
                .class(theme::primary_glow_button())
                .padding([10, 18])
                .on_press(Message::AddDevice),
            ]
            .spacing(16)
            .align_y(alignment::Vertical::Center),
        )
        .padding([18, 22])
        .width(Length::Fill)
        .class(theme::hero_banner());

        let content: Element<'_, Message> = if self.is_loaded && self.paired_devices.is_empty() {
            widget::column![
                hero_header,
                widget::container(
                    widget::column![
                        widget::icon::icon(icons::openscq30()).size(64),
                        widget::text::title3(fl!("no-devices-found")),
                        widget::text::body(fl!("no-devices-found-hint")),
                        widget::button::custom(
                            widget::row![
                                widget::icon::from_name("list-add-symbolic").size(16),
                                widget::text::body(fl!("add-device")),
                            ]
                            .spacing(8)
                            .align_y(alignment::Vertical::Center),
                        )
                        .class(theme::primary_glow_button())
                        .padding([10, 20])
                        .on_press(Message::AddDevice),
                    ]
                    .spacing(14)
                    .align_x(alignment::Horizontal::Center),
                )
                .padding(32)
                .width(Length::Fill)
                .class(theme::glass_card()),
            ]
            .spacing(18)
            .max_width(820)
            .into()
        } else {
            widget::column(iter::once(hero_header.into()).chain(self.items()))
                .spacing(14)
                .max_width(820)
                .into()
        };

        widget::scrollable(
            widget::container(content)
                .padding([20, 24])
                .width(Length::Fill)
                .center_x(Length::Fill),
        )
        .width(Length::Fill)
        .height(Length::Fill)
        .into()
    }

    fn items(&self) -> impl Iterator<Item = Element<'_, Message>> {
        self.paired_devices
            .iter()
            .enumerate()
            .map(move |(index, device)| {
                let info = product_catalog::product_info(device.model);
                let mut badges = widget::row![
                    widget::container(widget::text::caption(info.model_code))
                        .padding([3, 9])
                        .class(theme::status_pill(false)),
                    widget::container(widget::text::caption(info.category.label()))
                        .padding([3, 9])
                        .class(theme::status_pill(false)),
                ]
                .spacing(6);
                if device.is_demo {
                    badges = badges.push(
                        widget::container(widget::text::caption(fl!("demo-mode").to_uppercase()))
                            .padding([3, 9])
                            .class(theme::status_pill(true)),
                    );
                }

                widget::row![
                    widget::icon::icon(info.category.icon()).size(48),
                    widget::column![
                        widget::text::title4(device.model.translate()),
                        widget::text::caption(format!("{}", device.mac_address)),
                        badges,
                    ]
                    .spacing(5)
                    .width(Length::Fill),
                    widget::button::destructive(fl!("remove"))
                        .on_press(Message::RemoveDevice(index)),
                    widget::button::custom(widget::text::body(fl!("connect")))
                        .class(theme::primary_glow_button())
                        .padding([9, 18])
                        .on_press(Message::ConnectToDevice(index)),
                ]
                .spacing(14)
                .align_y(alignment::Vertical::Center)
                .apply(widget::container)
                .width(Length::Fill)
                .padding([16, 20])
                .class(theme::glass_card())
                .into()
            })
    }

    #[must_use]
    pub fn update(&mut self, message: Message) -> Action {
        match message {
            Message::ConnectToDevice(index) => {
                return Action::ConnectToDevice(self.paired_devices[index]);
            }
            Message::RemoveDevice(index) => {
                return Action::RemoveDevice(self.paired_devices[index]);
            }
            Message::AddDevice => return Action::AddDevice,
            Message::SetPairedDevices(paired_devices) => {
                self.paired_devices = paired_devices;
                self.is_loaded = true;
            }
            Message::Warning(message) => return Action::Warning(message),
        }
        Action::None
    }
}
