use std::{collections::HashMap, sync::Arc};

use cosmic::{
    Apply, Element, Task,
    iced::{Length, alignment, keyboard},
    widget::{self, menu::KeyBind},
};
use itertools::Itertools;
use openscq30_i18n::Translate;
use openscq30_lib::{
    DeviceModel, OpenSCQ30Session, connection::ConnectionDescriptor, storage::PairedDevice,
};
use strum::IntoEnumIterator;
use tracing::error;

use crate::{
    fl,
    product_catalog::{self, DeviceCategory},
    rtl, theme,
};

pub struct AddDeviceModel {
    stage: Stage,
    session: Arc<OpenSCQ30Session>,
    key_binds: HashMap<KeyBind, KeyBindAction>,
}

enum Stage {
    ModelSelection(ModelSelectionModel),
    SelectDevice(SelectDeviceModel),
    Error(String),
}

struct ModelSelectionModel {
    search_query: String,
    selected_category: Option<DeviceCategory>,
    search_widget_id: widget::Id,
    device_models_localized_lowercase: Vec<String>,
    device_models_lowercase: Vec<String>,
}
struct SelectDeviceModel {
    search_query: String,
    search_widget_id: widget::Id,
    devices: Option<Vec<ConnectionDescriptor>>,
    device_model: DeviceModel,
    is_demo_mode: bool,
}

#[derive(Clone, Debug)]
#[allow(clippy::enum_variant_names)]
pub enum Message {
    SetDeviceModelSearchQuery(String),
    SelectCategory(Option<DeviceCategory>),
    SelectModel(DeviceModel, bool),
    SelectDevice(usize, bool),
    SetDeviceList(Vec<ConnectionDescriptor>, bool),
    SetDeviceNameSearchQuery(String),
    SetErrorMessage(String),
}

pub enum Action {
    None,
    Task(Task<Message>),
    AddDevice(PairedDevice),
    FocusTextInput(cosmic::widget::Id),
}

impl AddDeviceModel {
    pub fn new(session: Arc<OpenSCQ30Session>) -> Self {
        Self {
            session,
            stage: Stage::ModelSelection(ModelSelectionModel {
                search_query: String::new(),
                selected_category: None,
                search_widget_id: widget::Id::unique(),
                device_models_localized_lowercase: DeviceModel::iter()
                    .map(|model| model.translate().to_lowercase())
                    .collect(),
                device_models_lowercase: DeviceModel::iter()
                    .map(|model| <&'static str>::from(model).to_lowercase())
                    .collect(),
            }),
            key_binds: key_binds(),
        }
    }

    pub fn view(&self) -> Element<'_, Message> {
        match &self.stage {
            Stage::ModelSelection(ui_model) => Self::device_model_selection(ui_model),
            Stage::SelectDevice(ui_model) => Self::select_device(ui_model),
            Stage::Error(message) => Self::error(message),
        }
    }

    fn device_model_selection(ui_model: &ModelSelectionModel) -> Element<'_, Message> {
        let search_query_lowercase = ui_model.search_query.to_lowercase();
        let filtered_models: Vec<DeviceModel> = DeviceModel::iter()
            .zip(&ui_model.device_models_lowercase)
            .zip(&ui_model.device_models_localized_lowercase)
            .map(|tuple| (tuple.0.0, tuple.0.1, tuple.1))
            .filter_map(|(device_model, model_name, localized_name)| {
                if let Some(category) = ui_model.selected_category
                    && product_catalog::product_info(device_model).category != category
                {
                    return None;
                }
                let maybe_index = localized_name.find(&search_query_lowercase);
                // Only search by model name if the search query is long enough to prevent including,
                // for example, all a30* devices when someone searches "30" to find "Soundcore Q30"
                if maybe_index.is_some()
                    || (search_query_lowercase.len() >= 4
                        && model_name.contains(&search_query_lowercase))
                {
                    Some((device_model, maybe_index.unwrap_or(usize::MAX)))
                } else {
                    None
                }
            })
            .sorted_by(|(_, left), (_, right)| left.cmp(right))
            .map(|(device_model, _)| device_model)
            .collect();

        let model_count = filtered_models.len();
        widget::responsive(move |size| {
            let columns = if size.width >= 1020.0 {
                3
            } else if size.width >= 640.0 {
                2
            } else {
                1
            };

            let rows = filtered_models
                .chunks(columns)
                .map(|chunk| {
                    let mut row = widget::row::with_capacity(columns)
                        .spacing(14)
                        .width(Length::Fill);
                    for &device_model in chunk {
                        let info = product_catalog::product_info(device_model);
                        let card_inner: Element<'_, Message> = match info.category {
                            DeviceCategory::OverEarHeadphones | DeviceCategory::PortableSpeaker => {
                                widget::column![
                                    widget::container(product_catalog::product_visual(
                                        device_model,
                                        108.0
                                    ))
                                    .width(Length::Fill)
                                    .height(Length::Fixed(122.0))
                                    .center(Length::Fill)
                                    .class(theme::product_stage()),
                                    widget::row![
                                        widget::container(widget::text::caption(info.model_code))
                                            .padding([2, 8])
                                            .class(theme::accent_pill(theme::CYAN_ACCENT)),
                                        widget::text::caption(info.category.label()),
                                    ]
                                    .spacing(8)
                                    .align_y(alignment::Vertical::Center),
                                    widget::text::title4(device_model.translate()),
                                    widget::text::caption(info.summary),
                                ]
                                .spacing(7)
                                .width(Length::Fill)
                                .into()
                            }
                            _ => widget::row![
                                widget::container(product_catalog::product_visual(
                                    device_model,
                                    74.0
                                ))
                                .width(Length::Fixed(88.0))
                                .height(Length::Fixed(88.0))
                                .center(Length::Fixed(88.0))
                                .class(theme::product_stage()),
                                widget::column![
                                    widget::text::heading(device_model.translate()),
                                    widget::row![
                                        widget::container(widget::text::caption(info.model_code))
                                            .padding([2, 8])
                                            .class(theme::status_pill(true)),
                                        widget::text::caption(info.category.short_label()),
                                    ]
                                    .spacing(6)
                                    .align_y(alignment::Vertical::Center),
                                    widget::text::caption(info.summary),
                                ]
                                .spacing(5)
                                .width(Length::Fill),
                            ]
                            .spacing(14)
                            .align_y(alignment::Vertical::Center)
                            .into(),
                        };

                        let card = widget::button::custom(card_inner)
                            .class(theme::product_card_button())
                            .padding([14, 16])
                            .width(Length::Fill)
                            .on_press(Message::SelectModel(device_model, false));
                        row = row.push(card);
                    }
                    for _ in chunk.len()..columns {
                        row = row.push(widget::space::horizontal().width(Length::Fill));
                    }
                    row.into()
                })
                .collect::<Vec<Element<'_, Message>>>();

            let rtl = rtl::is_rtl();
            let mut filter_chips = widget::row![
                widget::button::custom(widget::text::caption(fl!("all-categories")))
                    .class(theme::category_chip_button(
                        ui_model.selected_category.is_none()
                    ))
                    .padding([6, 14])
                    .on_press(Message::SelectCategory(None)),
            ]
            .spacing(8)
            .align_y(alignment::Vertical::Center);
            for cat in DeviceCategory::FILTER_CATEGORIES {
                let is_selected = ui_model.selected_category == Some(cat);
                filter_chips = filter_chips.push(
                    widget::button::custom(widget::text::caption(cat.short_label()))
                        .class(theme::category_chip_button(is_selected))
                        .padding([6, 14])
                        .on_press(Message::SelectCategory(Some(cat))),
                );
            }

            widget::column![
                widget::container(
                    widget::column![
                        rtl::dir_row(
                            vec![
                                widget::text::title2(fl!("select-device-model"))
                                    .width(Length::Fill)
                                    .into(),
                                widget::container(widget::text::caption(fl!(
                                    "models-count",
                                    count = model_count
                                )))
                                .padding([3, 10])
                                .class(theme::status_pill(true))
                                .into(),
                            ],
                            rtl,
                        )
                        .align_y(alignment::Vertical::Center),
                        widget::search_input(fl!("device-model"), &ui_model.search_query)
                            .id(ui_model.search_widget_id.clone())
                            .on_input(Message::SetDeviceModelSearchQuery),
                        widget::scrollable(filter_chips).direction(
                            cosmic::iced::widget::scrollable::Direction::Horizontal(
                                cosmic::iced::widget::scrollable::Scrollbar::hidden(),
                            ),
                        ),
                    ]
                    .spacing(12),
                )
                .padding([18, 22])
                .width(Length::Fill)
                .class(theme::hero_banner()),
                widget::scrollable(widget::column(rows).spacing(14).width(Length::Fill))
                    .width(Length::Fill)
                    .height(Length::Fill),
            ]
            .spacing(16)
            .padding([18, 24])
            .into()
        })
        .into()
    }

    fn select_device(ui_model: &SelectDeviceModel) -> Element<'_, Message> {
        widget::responsive(|size| {
            widget::column![
                widget::container(
                    widget::column![
                        widget::row![
                            widget::container(product_catalog::product_visual(
                                ui_model.device_model,
                                56.0
                            ))
                            .width(Length::Fixed(68.0))
                            .height(Length::Fixed(68.0))
                            .center(Length::Fixed(68.0))
                            .class(theme::product_stage()),
                            widget::text::title2(fl!(
                                "select-your",
                                name = ui_model.device_model.translate()
                            )),
                        ]
                        .spacing(12)
                        .align_y(alignment::Vertical::Center),
                        {
                            let search_input =
                                widget::search_input(fl!("device-name"), &ui_model.search_query)
                                    .id(ui_model.search_widget_id.clone())
                                    .on_input(Message::SetDeviceNameSearchQuery);
                            let demo_toggle = widget::toggler(ui_model.is_demo_mode)
                                .label(fl!("demo-mode"))
                                .spacing(4)
                                .on_toggle(|enabled| {
                                    Message::SelectModel(ui_model.device_model, enabled)
                                });
                            let refresh = widget::button::standard(fl!("refresh"))
                                .leading_icon(widget::icon::from_name("view-refresh-symbolic"))
                                .on_press(Message::SelectModel(
                                    ui_model.device_model,
                                    ui_model.is_demo_mode,
                                ));
                            if size.width < 450f32 {
                                Element::from(
                                    widget::column![
                                        search_input,
                                        widget::row![
                                            demo_toggle
                                                .apply(widget::container)
                                                .width(Length::Fill),
                                            refresh
                                                .apply(widget::container)
                                                .width(Length::Fill)
                                                .align_x(alignment::Horizontal::Right),
                                        ]
                                        .spacing(8)
                                        .align_y(alignment::Vertical::Center),
                                    ]
                                    .spacing(8),
                                )
                            } else {
                                widget::row![search_input, demo_toggle, refresh]
                                    .align_y(alignment::Vertical::Center)
                                    .spacing(8)
                                    .into()
                            }
                        }
                    ]
                    .spacing(12),
                )
                .padding([16, 20])
                .width(Length::Fill)
                .class(theme::hero_banner()),
                if let Some(devices) = &ui_model.devices {
                    let filtered: Vec<_> = devices
                        .iter()
                        .enumerate()
                        .filter(|(_, device)| {
                            device
                                .name
                                .to_lowercase()
                                .contains(&ui_model.search_query.to_lowercase())
                        })
                        .collect();
                    if filtered.is_empty() {
                        widget::container(widget::text::body(fl!("no-bluetooth-devices-found")))
                            .padding(24)
                            .width(Length::Fill)
                            .class(theme::glass_card())
                            .into()
                    } else {
                        widget::scrollable(
                            widget::column(filtered.into_iter().map(|(index, device)| {
                                widget::button::custom(
                                    widget::row![
                                        widget::text::heading(&device.name).width(Length::Fill),
                                        widget::container(widget::text::caption(
                                            device.mac_address.to_string(),
                                        ))
                                        .padding([3, 9])
                                        .class(theme::status_pill(ui_model.is_demo_mode)),
                                    ]
                                    .align_y(alignment::Vertical::Center),
                                )
                                .name(&device.name)
                                .class(theme::product_card_button())
                                .padding([12, 16])
                                .width(Length::Fill)
                                .on_press(Message::SelectDevice(index, ui_model.is_demo_mode))
                                .into()
                            }))
                            .spacing(10),
                        )
                        .into()
                    }
                } else {
                    Self::loading()
                }
            ]
            .spacing(14)
            .padding([16, 20])
            .into()
        })
        .into()
    }

    fn loading() -> Element<'static, Message> {
        widget::progress_bar::indeterminate_circular()
            .apply(widget::container)
            .center(Length::Fill)
            .into()
    }

    fn error(message: &str) -> Element<'_, Message> {
        widget::column![
            widget::text::title2(fl!("error-loading-devices")),
            widget::text::monotext(message),
        ]
        .apply(widget::container)
        .center(Length::Fill)
        .into()
    }

    #[must_use]
    pub fn update(&mut self, message: Message) -> Action {
        match message {
            Message::SetDeviceModelSearchQuery(query) => {
                if let Stage::ModelSelection(ref mut ui_model) = self.stage {
                    ui_model.search_query = query;
                }
            }
            Message::SelectCategory(category) => {
                if let Stage::ModelSelection(ref mut ui_model) = self.stage {
                    ui_model.selected_category = category;
                }
            }
            Message::SelectModel(device_model, is_demo_mode) => {
                if let Stage::SelectDevice(ref mut ui_model) = self.stage {
                    // if we're already on the select device page, don't clear the search and such
                    ui_model.device_model = device_model;
                    ui_model.is_demo_mode = is_demo_mode;
                    ui_model.devices = None;
                } else {
                    self.stage = Stage::SelectDevice(SelectDeviceModel {
                        search_query: String::new(),
                        search_widget_id: widget::Id::unique(),
                        devices: None,
                        device_model,
                        is_demo_mode,
                    });
                }
                let session = self.session.clone();
                return Action::Task(Task::perform(
                    async move {
                        if is_demo_mode {
                            session.list_demo_devices(device_model).await
                        } else {
                            session.list_devices(device_model).await
                        }
                    },
                    move |result| match result {
                        Ok(devices) => Message::SetDeviceList(devices, is_demo_mode),
                        Err(err) => {
                            error!("{} fetching devices: {err:?}", device_model);
                            Message::SetErrorMessage(format!("{err}"))
                        }
                    },
                ));
            }
            Message::SetDeviceList(devices, is_demo_mode) => {
                if let Stage::SelectDevice(ref mut ui_model) = self.stage {
                    ui_model.devices = Some(devices);
                    ui_model.is_demo_mode = is_demo_mode;
                }
            }
            Message::SetDeviceNameSearchQuery(query) => {
                if let Stage::SelectDevice(ref mut ui_model) = self.stage {
                    ui_model.search_query = query;
                }
            }
            Message::SetErrorMessage(message) => self.stage = Stage::Error(message),
            Message::SelectDevice(index, is_demo) => {
                if let Stage::SelectDevice(ui_model) = &self.stage
                    && let Some(devices) = &ui_model.devices
                {
                    let descriptor = devices[index].clone();
                    return Action::AddDevice(PairedDevice {
                        mac_address: descriptor.mac_address,
                        model: ui_model.device_model,
                        is_demo,
                    });
                }
            }
        }
        Action::None
    }

    #[must_use]
    pub fn on_key_pressed(
        &mut self,
        modifiers: keyboard::Modifiers,
        key: &keyboard::Key,
        physical_key: &keyboard::key::Physical,
    ) -> Action {
        let action = self
            .key_binds
            .iter()
            .find(|(bind, _)| bind.matches(modifiers, key, Some(physical_key)))
            .map(|(_, action)| action)
            .copied();
        if let Some(action) = action {
            self.handle_key_bind_action(action)
        } else {
            Action::None
        }
    }

    fn handle_key_bind_action(&mut self, action: KeyBindAction) -> Action {
        match action {
            KeyBindAction::Find => match &self.stage {
                Stage::ModelSelection(model_selection) => {
                    Action::FocusTextInput(model_selection.search_widget_id.clone())
                }
                Stage::SelectDevice(select_device) => {
                    Action::FocusTextInput(select_device.search_widget_id.clone())
                }
                _ => Action::None,
            },
        }
    }
}

#[derive(Clone, Copy)]
enum KeyBindAction {
    Find,
}

fn key_binds() -> HashMap<KeyBind, KeyBindAction> {
    let mut key_binds = HashMap::new();

    key_binds.insert(
        KeyBind {
            modifiers: vec![cosmic::widget::menu::key_bind::Modifier::Ctrl],
            key: keyboard::Key::Character("f".into()),
        },
        KeyBindAction::Find,
    );

    key_binds
}
