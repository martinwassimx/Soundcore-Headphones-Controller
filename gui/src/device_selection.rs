use std::sync::Arc;

use cosmic::{
    Apply, Element, Task,
    iced::{Length, alignment},
    widget,
};
use openscq30_i18n::Translate;
use openscq30_lib::{OpenSCQ30Session, storage::PairedDevice};

use crate::{fl, handle_soft_error, icons, product_catalog, rtl, theme, utils::coalesce_result};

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
        let paired_count = self.paired_devices.len();
        let rtl = rtl::is_rtl();

        widget::responsive(move |size| {
            let hero_header = widget::container(
                rtl::dir_row(
                    vec![
                        widget::icon::icon(icons::openscq30()).size(54).into(),
                        widget::column![
                            rtl::dir_row(
                                vec![
                                    widget::text::title2(fl!("openscq30")).into(),
                                    widget::container(widget::text::caption(fl!(
                                        "paired-count",
                                        count = paired_count
                                    )))
                                    .padding([3, 10])
                                    .class(theme::status_pill(paired_count > 0))
                                    .into(),
                                ],
                                rtl,
                            )
                            .spacing(10)
                            .align_y(alignment::Vertical::Center),
                            widget::text::body(format!(
                                "Ma Soundcore Headphones Controller • {}",
                                fl!("select-device")
                            )),
                        ]
                        .spacing(4)
                        .align_x(rtl::align_start(rtl))
                        .width(Length::Fill)
                        .into(),
                        widget::button::custom(
                            rtl::dir_row(
                                vec![
                                    widget::icon::from_name("list-add-symbolic").size(16).into(),
                                    widget::text::body(fl!("add-device")).into(),
                                ],
                                rtl,
                            )
                            .spacing(8)
                            .align_y(alignment::Vertical::Center),
                        )
                        .class(theme::primary_glow_button())
                        .padding([11, 20])
                        .on_press(Message::AddDevice)
                        .into(),
                    ],
                    rtl,
                )
                .spacing(18)
                .align_y(alignment::Vertical::Center),
            )
            .padding([20, 24])
            .width(Length::Fill)
            .class(theme::hero_banner());

            let max_w = 1040.0_f32;
            let body: Element<'_, Message> = if self.is_loaded && self.paired_devices.is_empty() {
                widget::column![
                    hero_header,
                    widget::container(
                        widget::column![
                            widget::icon::icon(icons::openscq30()).size(72),
                            widget::text::title2(fl!("no-devices-found")),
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
                            .padding([12, 24])
                            .on_press(Message::AddDevice),
                        ]
                        .spacing(16)
                        .align_x(alignment::Horizontal::Center),
                    )
                    .padding([40, 32])
                    .width(Length::Fill)
                    .class(theme::showcase_card()),
                ]
                .spacing(20)
                .max_width(max_w)
                .into()
            } else if let Some((featured_idx, featured)) =
                self.paired_devices.iter().enumerate().next()
            {
                let featured_card = Self::featured_showcase(featured_idx, featured, size.width);
                let mut col = widget::column![hero_header, featured_card].spacing(18);

                if self.paired_devices.len() > 1 {
                    let cols = if size.width >= 760.0 { 2 } else { 1 };
                    let rest: Vec<(usize, &PairedDevice)> =
                        self.paired_devices.iter().enumerate().skip(1).collect();
                    let grid_rows: Vec<Element<'_, Message>> = rest
                        .chunks(cols)
                        .map(|chunk| {
                            let mut row = widget::row::with_capacity(cols)
                                .spacing(14)
                                .width(Length::Fill);
                            for &(idx, device) in chunk {
                                row = row.push(Self::device_card(idx, device));
                            }
                            for _ in chunk.len()..cols {
                                row = row.push(widget::space::horizontal().width(Length::Fill));
                            }
                            row.into()
                        })
                        .collect();

                    col = col.push(
                        widget::column![
                            widget::row![
                                widget::text::title4(fl!("select-device")),
                                widget::container(widget::text::caption(format!(
                                    "{}",
                                    self.paired_devices.len() - 1
                                )))
                                .padding([2, 8])
                                .class(theme::status_pill(false)),
                            ]
                            .spacing(8)
                            .align_y(alignment::Vertical::Center),
                            widget::column(grid_rows).spacing(12).width(Length::Fill),
                        ]
                        .spacing(12),
                    );
                }

                col.max_width(max_w).into()
            } else {
                widget::column![hero_header].max_width(max_w).into()
            };

            widget::scrollable(
                widget::container(body)
                    .padding([22, 28])
                    .width(Length::Fill)
                    .center_x(Length::Fill),
            )
            .width(Length::Fill)
            .height(Length::Fill)
            .into()
        })
        .into()
    }

    fn featured_showcase(index: usize, device: &PairedDevice, width: f32) -> Element<'_, Message> {
        let info = product_catalog::product_info(device.model);
        let stage_size = if width >= 720.0 { 164.0 } else { 120.0 };
        let visual = widget::container(product_catalog::product_visual(
            device.model,
            stage_size - 20.0,
        ))
        .width(Length::Fixed(stage_size))
        .height(Length::Fixed(stage_size))
        .center(Length::Fixed(stage_size))
        .class(theme::product_stage());

        let mut badges = widget::row![
            widget::container(widget::text::caption(info.model_code))
                .padding([3, 10])
                .class(theme::accent_pill(theme::CYAN_ACCENT)),
            widget::container(widget::text::caption(info.category.label()))
                .padding([3, 10])
                .class(theme::status_pill(false)),
        ]
        .spacing(8);
        if device.is_demo {
            badges = badges.push(
                widget::container(widget::text::caption(fl!("demo-mode").to_uppercase()))
                    .padding([3, 10])
                    .class(theme::accent_pill(theme::VIOLET_ACCENT)),
            );
        }

        let rtl = rtl::is_rtl();
        let details = widget::column![
            badges,
            widget::text::title2(device.model.translate()),
            widget::text::body(info.summary),
            widget::text::caption(format!("MAC  {}", device.mac_address)),
            rtl::dir_row(
                vec![
                    widget::button::custom(
                        rtl::dir_row(
                            vec![
                                widget::icon::from_name("audio-headphones-symbolic")
                                    .size(16)
                                    .into(),
                                widget::text::body(fl!("connect")).into(),
                            ],
                            rtl,
                        )
                        .spacing(8)
                        .align_y(alignment::Vertical::Center),
                    )
                    .class(theme::primary_glow_button())
                    .padding([11, 22])
                    .on_press(Message::ConnectToDevice(index))
                    .into(),
                    widget::button::destructive(fl!("remove"))
                        .on_press(Message::RemoveDevice(index))
                        .into(),
                ],
                rtl,
            )
            .spacing(10)
            .align_y(alignment::Vertical::Center),
        ]
        .spacing(8)
        .align_x(rtl::align_start(rtl))
        .width(Length::Fill);

        let content: Element<'_, Message> = if width >= 580.0 {
            rtl::dir_row(vec![visual.into(), details.into()], rtl)
                .spacing(24)
                .align_y(alignment::Vertical::Center)
                .into()
        } else {
            widget::column![visual, details]
                .spacing(16)
                .align_x(alignment::Horizontal::Center)
                .into()
        };

        widget::container(content)
            .padding([22, 26])
            .width(Length::Fill)
            .class(theme::showcase_card())
            .into()
    }

    fn device_card(index: usize, device: &PairedDevice) -> Element<'_, Message> {
        let info = product_catalog::product_info(device.model);
        let stage = widget::container(product_catalog::product_visual(device.model, 68.0))
            .width(Length::Fixed(84.0))
            .height(Length::Fixed(84.0))
            .center(Length::Fixed(84.0))
            .class(theme::product_stage());

        let mut badges = widget::row![
            widget::container(widget::text::caption(info.model_code))
                .padding([2, 8])
                .class(theme::status_pill(false)),
            widget::container(widget::text::caption(info.category.short_label()))
                .padding([2, 8])
                .class(theme::status_pill(false)),
        ]
        .spacing(6);
        if device.is_demo {
            badges = badges.push(
                widget::container(widget::text::caption(fl!("demo-mode").to_uppercase()))
                    .padding([2, 8])
                    .class(theme::status_pill(true)),
            );
        }

        let rtl = rtl::is_rtl();
        rtl::dir_row(
            vec![
                stage.into(),
                widget::column![
                    widget::text::title4(device.model.translate()),
                    widget::text::caption(format!("{}", device.mac_address)),
                    badges,
                ]
                .spacing(5)
                .align_x(rtl::align_start(rtl))
                .width(Length::Fill)
                .into(),
                widget::column![
                    widget::button::custom(widget::text::body(fl!("connect")))
                        .class(theme::primary_glow_button())
                        .padding([8, 16])
                        .on_press(Message::ConnectToDevice(index)),
                    widget::button::destructive(fl!("remove"))
                        .on_press(Message::RemoveDevice(index)),
                ]
                .spacing(6)
                .align_x(rtl::align_end(rtl))
                .into(),
            ],
            rtl,
        )
        .spacing(14)
        .align_y(alignment::Vertical::Center)
        .apply(widget::container)
        .width(Length::Fill)
        .padding([14, 18])
        .class(theme::glass_card())
        .into()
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
