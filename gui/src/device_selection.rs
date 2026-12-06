use std::{iter, sync::Arc};

use cosmic::{
    Apply, Element, Task,
    iced::{Length, alignment},
    widget,
};
use openscq30_i18n::Translate;
use openscq30_lib::{OpenSCQ30Session, storage::PairedDevice};

use crate::{fl, handle_soft_error, utils::coalesce_result};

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
        let header = widget::row![
            widget::text::title2(fl!("select-device")).width(Length::Fill),
            widget::button::standard(fl!("add-device"))
                .leading_icon(widget::icon::from_name("list-add-symbolic"))
                .on_press(Message::AddDevice),
        ]
        .align_y(alignment::Vertical::Center);

        let content: Element<'_, Message> = if self.is_loaded && self.paired_devices.is_empty() {
            widget::column![
                header,
                widget::container(
                    widget::column![
                        widget::icon::from_name("audio-headphones-symbolic").size(48),
                        widget::text::title3(fl!("no-devices-found")),
                        widget::text::body(fl!("no-devices-found-hint")),
                        widget::button::suggested(fl!("add-device"))
                            .leading_icon(widget::icon::from_name("list-add-symbolic"))
                            .on_press(Message::AddDevice),
                    ]
                    .spacing(12)
                    .align_x(alignment::Horizontal::Center),
                )
                .padding(24)
                .width(Length::Fill)
                .class(cosmic::style::Container::Card)
                .apply(widget::container)
                .padding([24, 0]),
            ]
            .spacing(16)
            .max_width(720)
            .into()
        } else {
            widget::column(iter::once(header.into()).chain(self.items()))
                .spacing(12)
                .max_width(720)
                .into()
        };

        widget::scrollable(
            widget::container(content)
                .padding([16, 20])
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
                widget::row![
                    widget::icon::from_name("audio-headphones-symbolic").size(28),
                    widget::column![
                        widget::text::heading(device.model.translate()),
                        widget::text::caption(format!("{} • {}", device.model, device.mac_address)),
                    ]
                    .push_maybe(
                        device
                            .is_demo
                            .then(|| fl!("demo-mode").to_uppercase())
                            .map(widget::text::caption),
                    )
                    .spacing(2)
                    .width(Length::Fill),
                    widget::button::destructive(fl!("remove"))
                        .on_press(Message::RemoveDevice(index)),
                    widget::button::suggested(fl!("connect"))
                        .on_press(Message::ConnectToDevice(index)),
                ]
                .spacing(12)
                .align_y(alignment::Vertical::Center)
                .apply(widget::container)
                .width(Length::Fill)
                .padding(16)
                .class(cosmic::style::Container::Card)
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
