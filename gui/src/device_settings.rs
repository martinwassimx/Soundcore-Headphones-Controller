mod controls;
mod legacy_migration;
mod quick_presets;

use std::{
    borrow::Cow,
    collections::{HashMap, hash_map},
    path::PathBuf,
};

use cosmic::{
    Element, Task,
    app::context_drawer::ContextDrawer,
    iced::{Length, keyboard},
    widget::{self, menu::KeyBind, nav_bar},
};
use legacy_migration::LegacyMigrationModel;
use openscq30_i18n::Translate;
use openscq30_lib::{
    connection::ConnectionStatus,
    quick_presets::QuickPresetsHandler,
    settings::{self, CategoryId, Setting, SettingId, Value},
};
use tracing::{Instrument, debug};

use crate::{
    app::DebugOpenSCQ30Device,
    eq_sharing, equalizer_line, fl, handle_soft_error,
    openscq30_v1_migration::{self, LegacyEqualizerProfile},
    product_catalog, rtl, theme, throttle,
    utils::coalesce_result,
};

#[derive(Debug, Clone)]
pub enum Message {
    QuickPresets(quick_presets::Message),
    Throttle(throttle::Message),
    SetSetting(SettingId, Value),
    SetEqualizerBand(SettingId, u8, i16),
    RefreshSettings,
    Warning(String),
    CancelDialog,
    ShowModifiableSelectAddDialog(SettingId),
    ShowModifiableSelectRemoveDialog(SettingId),
    ModifiableSelectAddDialogSubmit(Option<String>),
    ModifiableSelectAddDialogSetName(String),
    ModifiableSelectRemoveDialogSubmit,
    AddLegacyEqualizerMigrationPage(HashMap<String, LegacyEqualizerProfile>),
    LegacyMigration(legacy_migration::Message),
    None,
    CopyToClipboard(String),
    SetImportString(SettingId, String),
    AskConfirmImportString(SettingId, String),
    ConfirmImportString,
    Disconnect,
    SetTimeTwelveHour(SettingId, String),
    SetTimeMinute(SettingId, String),
    SetTimePm(SettingId, bool),
    RefreshTimeTwelveHour(SettingId),
    TickAnimation,
    CopyCurrentEqCode,
    SetEqShareInput(String),
    PasteEqCodeFromClipboard,
    EqCodePasted(Option<String>),
    ValidateEqCode,
    ClearEqCode,
    ApplyDecodedEqCode,
}

impl From<quick_presets::Message> for Message {
    fn from(message: quick_presets::Message) -> Self {
        Self::QuickPresets(message)
    }
}

impl From<throttle::Message> for Message {
    fn from(message: throttle::Message) -> Self {
        Self::Throttle(message)
    }
}

#[must_use]
pub enum Action {
    Task(Task<Message>),
    Warning(String),
    FocusTextInput(widget::Id),
    None,
    Disconnect,
}

pub struct DeviceSettingsModel {
    device: DebugOpenSCQ30Device,
    nav_model: nav_bar::Model,
    settings_order: Vec<SettingId>,
    settings: HashMap<SettingId, SettingUiState>,
    dialog: Option<Dialog>,
    legacy_equalizer_migration: Option<legacy_migration::LegacyMigrationModel>,
    quick_presets_model: quick_presets::QuickPresetsModel,
    throttle: throttle::Throttle,
    key_binds: HashMap<KeyBind, KeyBindAction>,
    eq_anim_values: HashMap<SettingId, Vec<f32>>,
    eq_share_input: String,
    last_copied_eq_code: Option<String>,
    eq_share_preview: Option<Result<(eq_sharing::DecodedEqCode, Vec<i16>), String>>,
    eq_share_status: Option<(bool, String)>,
}

#[derive(Debug)]
struct SettingUiState {
    setting_id: SettingId,
    translated_name: String,
    variant_state: SettingVariantUiState,
}

#[derive(Debug)]
enum SettingVariantUiState {
    Toggle {
        value: bool,
    },
    I32Range {
        setting: settings::Range<i32>,
        value: i32,
    },
    Select {
        setting: settings::Select,
        value: Cow<'static, str>,
    },
    OptionalSelect {
        setting: settings::Select,
        value: Option<Cow<'static, str>>,
    },
    ModifiableSelect {
        setting: settings::Select,
        value: Option<Cow<'static, str>>,
    },
    MultiSelect {
        setting: settings::Select,
        values: Vec<Cow<'static, str>>,
    },
    MultiSelectWithRemove {
        setting: settings::Select,
        values: Vec<Cow<'static, str>>,
    },
    Equalizer {
        setting: settings::Equalizer,
        read_only: bool,
        value: Vec<i16>,
    },
    PresetEqualizerProfileSelect {
        select: settings::Select,
        value: Option<Cow<'static, str>>,
    },
    Information {
        translated_value: String,
    },
    ImportString {
        text: String,
        confirmation_message: Option<String>,
    },
    HueColorPicker {
        /// in degrees, 0 to 360
        hue: f32,
    },
    Action,
    TimeOfDay {
        minutes_after_midnight: MinutesAfterMidnight,
        hour_text: Option<String>,
        minute_text: Option<String>,
    },
}

impl From<Setting> for SettingVariantUiState {
    fn from(setting: Setting) -> Self {
        match setting {
            Setting::Toggle { value } => Self::Toggle { value },
            Setting::I32Range { setting, value } => Self::I32Range { setting, value },
            Setting::Select { setting, value } => Self::Select { setting, value },
            Setting::OptionalSelect { setting, value } => Self::OptionalSelect { setting, value },
            Setting::ModifiableSelect { setting, value } => {
                Self::ModifiableSelect { setting, value }
            }
            Setting::MultiSelect { setting, values } => Self::MultiSelect { setting, values },
            Setting::MultiSelectWithRemove { setting, values } => {
                Self::MultiSelectWithRemove { setting, values }
            }
            Setting::Equalizer {
                setting,
                read_only,
                value,
            } => Self::Equalizer {
                setting,
                read_only,
                value,
            },
            Setting::PresetEqualizerProfileSelect {
                equalizer: _,
                select,
                presets: _,
                value,
            } => Self::PresetEqualizerProfileSelect { select, value },
            Setting::Information {
                value: _,
                translated_value,
            } => Self::Information { translated_value },
            Setting::ImportString {
                confirmation_message,
            } => Self::ImportString {
                text: String::new(),
                confirmation_message,
            },
            Setting::HueColorPicker { hue } => Self::HueColorPicker { hue },
            Setting::Action => Self::Action,
            Setting::TimeOfDay {
                minutes_after_midnight,
            } => Self::TimeOfDay {
                minutes_after_midnight: MinutesAfterMidnight(minutes_after_midnight),
                hour_text: None,
                minute_text: None,
            },
        }
    }
}

#[derive(Debug, Clone, Copy)]
struct MinutesAfterMidnight(i32);

impl MinutesAfterMidnight {
    fn twenty_four_hour(self) -> i32 {
        self.0 / 60
    }

    fn twelve_hour(self) -> i32 {
        let twelve_hour_from_zero = self.twenty_four_hour() % 12;
        if twelve_hour_from_zero == 0 {
            12
        } else {
            twelve_hour_from_zero
        }
    }

    fn minute(self) -> i32 {
        self.0 % 60
    }

    fn with_twenty_four_hour(self, twenty_four_hour: i32) -> Self {
        let twenty_four_hour = twenty_four_hour.clamp(0, 23);
        Self(twenty_four_hour * 60 + self.minute())
    }

    fn with_twelve_hour(self, twelve_hour: i32) -> Self {
        let twelve_hour = twelve_hour.clamp(1, 12);
        let twelve_hour_from_zero = if twelve_hour == 12 { 0 } else { twelve_hour };
        let pm_offset = if self.is_pm() { 12 * 60 } else { 0 };
        Self(pm_offset + twelve_hour_from_zero * 60 + self.minute())
    }

    fn with_minute(self, minute: i32) -> Self {
        let minute = minute.clamp(0, 59);
        Self(self.twenty_four_hour() * 60 + minute)
    }

    fn is_pm(self) -> bool {
        self.twenty_four_hour() >= 12
    }

    fn with_pm(self, is_pm: bool) -> Self {
        if is_pm && !self.is_pm() {
            self.with_twenty_four_hour(self.twenty_four_hour() + 12)
        } else if !is_pm && self.is_pm() {
            self.with_twenty_four_hour(self.twenty_four_hour() - 12)
        } else {
            self
        }
    }
}

impl SettingVariantUiState {
    fn update(&mut self, setting: Setting) {
        // We only need to cover the cases where self and setting are the same variant and there is
        // state that will not be reconstructed by Self::from.
        // For the variant mismatch case, we can throw away any variant specific state.
        match (self, setting) {
            (
                Self::ImportString {
                    text: _,
                    confirmation_message,
                },
                Setting::ImportString {
                    confirmation_message: new_confirmation_message,
                },
            ) => {
                *confirmation_message = new_confirmation_message;
            }
            (
                Self::TimeOfDay {
                    minutes_after_midnight,
                    ..
                },
                Setting::TimeOfDay {
                    minutes_after_midnight: new_minutes_after_midnight,
                },
            ) if minutes_after_midnight.0 == new_minutes_after_midnight => {
                // Don't reset text inputs if the time hasn't changed
            }
            (this, setting) => *this = setting.into(),
        }
    }
}

enum Dialog {
    ModifiableSelectAdd(SettingId, String),
    ModifiableSelectRemove(SettingId, Cow<'static, str>),
    ImportStringConfirm(SettingId, String),
}

#[derive(Clone, Copy)]
enum CustomCategory {
    QuickPresets,
    LegacyEqualizerMigration,
}

enum SettingDisplayKind<'a, Message> {
    Single(Element<'a, Message>),
    Vec(Vec<Element<'a, Message>>),
    ListButton(widget::list::ListButton<'a, Message>),
    ListButtonVec(Vec<widget::list::ListButton<'a, Message>>),
}

impl<'a, Message> From<Element<'a, Message>> for SettingDisplayKind<'a, Message> {
    fn from(value: Element<'a, Message>) -> Self {
        Self::Single(value)
    }
}

impl<'a, Message> From<Vec<Element<'a, Message>>> for SettingDisplayKind<'a, Message> {
    fn from(value: Vec<Element<'a, Message>>) -> Self {
        Self::Vec(value)
    }
}

impl<'a, Message> From<widget::list::ListButton<'a, Message>> for SettingDisplayKind<'a, Message> {
    fn from(value: widget::list::ListButton<'a, Message>) -> Self {
        Self::ListButton(value)
    }
}

impl<'a, Message> From<Vec<widget::list::ListButton<'a, Message>>>
    for SettingDisplayKind<'a, Message>
{
    fn from(value: Vec<widget::list::ListButton<'a, Message>>) -> Self {
        Self::ListButtonVec(value)
    }
}

impl DeviceSettingsModel {
    pub fn new(
        device: DebugOpenSCQ30Device,
        quick_presets_handler: QuickPresetsHandler,
        config_dir: PathBuf,
    ) -> (Self, Task<Message>) {
        let mut nav_model = nav_bar::Model::default();
        for category in device.categories() {
            nav_model.insert().text(category.translate()).data(category);
        }
        nav_model
            .insert()
            .text(fl!("quick-presets"))
            .data(CustomCategory::QuickPresets);
        nav_model.activate_position(0);

        // watch will close when we drop the device, so this will clean itself up
        let mut watch = device.0.watch_for_changes();
        let stream = cosmic::iced::stream::channel(1, async move |mut output| {
            while watch.changed().await.is_ok() {
                match output.try_send(Message::RefreshSettings) {
                    Err(err) if err.is_disconnected() => return,
                    _ => (),
                }
            }
            debug!("stopping state change watcher task");
        });

        let (quick_presets_model, quick_presets_refresh_task) =
            quick_presets::QuickPresetsModel::new(device.clone(), quick_presets_handler);

        let mut connection_status = device.0.connection_status();
        let watch_for_disconnect_task = Task::future(
            async move {
                loop {
                    if matches!(*connection_status.borrow(), ConnectionStatus::Disconnected) {
                        tracing::info!("device disconnected");
                        return Message::Disconnect;
                    }
                    if connection_status.changed().await.is_err() {
                        // sender is dropped, which means device was dropped, which means DeviceSettingsModel was dropped
                        // in that case, bail
                        tracing::debug!("connection status sender dropped, bailing");
                        return Message::None;
                    }
                }
            }
            .instrument(tracing::info_span!("watch_for_disconnect_task")),
        );

        let mut model = Self {
            throttle: throttle::Throttle::new(device.0.clone()),
            device,
            nav_model,
            settings_order: Vec::new(),
            settings: HashMap::new(),
            dialog: None,
            legacy_equalizer_migration: None,
            quick_presets_model,
            key_binds: key_binds(),
            eq_anim_values: HashMap::new(),
            eq_share_input: String::new(),
            last_copied_eq_code: None,
            eq_share_preview: None,
            eq_share_status: None,
        };
        let task = Task::batch([
            model.refresh(),
            quick_presets_refresh_task.map(Into::into),
            Self::initialize_legacy_migration(config_dir),
            Task::stream(stream),
            watch_for_disconnect_task,
        ]);
        (model, task)
    }

    fn initialize_legacy_migration(config_dir: PathBuf) -> Task<Message> {
        Task::future(async move {
            let profiles = match openscq30_v1_migration::all_equalizer_profiles(config_dir).await {
                Ok(profiles) => profiles,
                Err(err) => match err {
                    openscq30_v1_migration::FetchProfilesError::NoLegacyConfig => {
                        return Message::None;
                    }
                    _ => {
                        tracing::error!("error loading legacy config file: {err:?}");
                        return Message::None;
                    }
                },
            };
            Message::AddLegacyEqualizerMigrationPage(profiles)
        })
    }

    pub fn on_nav_select(&mut self, id: nav_bar::Id) -> Task<Message> {
        self.nav_model.activate(id);
        self.refresh()
    }

    fn refresh(&mut self) -> Task<Message> {
        Task::batch([self.refresh_settings()])
    }

    fn refresh_settings(&mut self) -> Task<Message> {
        if let Some(category_id) = self.nav_model.active_data::<CategoryId>() {
            let mut settings_order = self.device.settings_in_category(category_id);
            let settings = settings_order
                .iter()
                .copied()
                .flat_map(|setting_id| {
                    self.throttle
                        .setting(&setting_id)
                        .map(|value| (setting_id, value))
                })
                .collect::<HashMap<SettingId, Setting>>();

            // remove setting ids that are currently unavailable from the ordering
            settings_order.retain(|setting_id| settings.contains_key(setting_id));
            self.settings_order = settings_order;

            // remove setting ui state for settings that no longer exist
            self.settings
                .retain(|setting_id, _| settings.contains_key(setting_id));

            // update existing setting ui state, or add new state for newly introduced settings
            for (setting_id, setting) in settings.into_iter() {
                match self.settings.entry(setting_id) {
                    hash_map::Entry::Occupied(mut occupied_entry) => {
                        occupied_entry.get_mut().variant_state.update(setting);
                    }
                    hash_map::Entry::Vacant(vacant_entry) => {
                        vacant_entry.insert(SettingUiState {
                            setting_id,
                            translated_name: setting_id.translate(),
                            variant_state: setting.into(),
                        });
                    }
                }
            }
            for (setting_id, ui_state) in &self.settings {
                if let SettingVariantUiState::Equalizer { value, .. } = &ui_state.variant_state {
                    self.eq_anim_values
                        .entry(*setting_id)
                        .and_modify(|anim| {
                            if anim.len() != value.len() {
                                *anim = value.iter().map(|&v| f32::from(v)).collect();
                            }
                        })
                        .or_insert_with(|| value.iter().map(|&v| f32::from(v)).collect());
                }
            }
        }
        Task::none()
    }

    pub fn refresh_translations(&mut self) -> Task<Message> {
        let active_category = self.nav_model.active_data::<CategoryId>().copied();
        let active_custom = self.nav_model.active_data::<CustomCategory>().copied();

        let mut nav_model = nav_bar::Model::default();
        for category in self.device.categories() {
            let item = nav_model.insert().text(category.translate()).data(category);
            if Some(category) == active_category {
                let id = item.id();
                nav_model.activate(id);
            }
        }
        let qp_item = nav_model
            .insert()
            .text(fl!("quick-presets"))
            .data(CustomCategory::QuickPresets);
        if matches!(active_custom, Some(CustomCategory::QuickPresets)) {
            let id = qp_item.id();
            nav_model.activate(id);
        }
        if self.legacy_equalizer_migration.is_some() {
            let lm_item = nav_model
                .insert()
                .text(fl!("legacy-equalizer-profile-migration"))
                .data(CustomCategory::LegacyEqualizerMigration);
            if matches!(
                active_custom,
                Some(CustomCategory::LegacyEqualizerMigration)
            ) {
                let id = lm_item.id();
                nav_model.activate(id);
            }
        }
        self.nav_model = nav_model;

        for state in self.settings.values_mut() {
            state.translated_name = state.setting_id.translate();
        }
        self.refresh_settings()
    }

    pub fn is_animating(&self) -> bool {
        self.eq_anim_values.iter().any(|(id, anim)| {
            if let Some(SettingUiState {
                variant_state: SettingVariantUiState::Equalizer { value, .. },
                ..
            }) = self.settings.get(id)
            {
                anim.len() == value.len()
                    && anim
                        .iter()
                        .zip(value.iter())
                        .any(|(&a, &t)| (a - f32::from(t)).abs() > 0.05)
            } else {
                false
            }
        })
    }

    pub fn nav_model(&self) -> Option<&nav_bar::Model> {
        Some(&self.nav_model)
    }

    pub fn dialog(&self) -> Option<Element<'_, Message>> {
        self.quick_presets_model
            .dialog()
            .map(|dialog| dialog.map(Into::into))
            .or_else(|| {
                self.dialog.as_ref().map(|dialog| match dialog {
                    Dialog::ModifiableSelectAdd(setting_id, name) => widget::dialog()
                        .title({
                            let setting_name = setting_id.translate();
                            fl!("add-item", name = setting_name.as_str())
                        })
                        .control(
                            widget::text_input(fl!("name"), name)
                                .id(widget::Id::new(
                                    "optional-select-dialog-add-item-text-input",
                                ))
                                .on_input(Message::ModifiableSelectAddDialogSetName)
                                .on_submit(|name| {
                                    Message::ModifiableSelectAddDialogSubmit(Some(name))
                                }),
                        )
                        .primary_action(
                            widget::button::suggested(fl!("create"))
                                .on_press(Message::ModifiableSelectAddDialogSubmit(None)),
                        )
                        .secondary_action(
                            widget::button::destructive(fl!("cancel"))
                                .on_press(Message::CancelDialog),
                        )
                        .into(),
                    Dialog::ModifiableSelectRemove(_setting_id, name) => widget::dialog()
                        .title(fl!("remove-item", name = name.as_ref()))
                        .body(fl!("remove-item-confirm", name = name.as_ref()))
                        .primary_action(
                            widget::button::destructive(fl!("remove"))
                                .on_press(Message::ModifiableSelectRemoveDialogSubmit),
                        )
                        .secondary_action(
                            widget::button::text(fl!("cancel")).on_press(Message::CancelDialog),
                        )
                        .into(),
                    Dialog::ImportStringConfirm(setting_id, _text) => widget::dialog()
                        .title(setting_id.translate())
                        .body(
                            if let Some(SettingVariantUiState::ImportString {
                                confirmation_message: Some(confirmation_message),
                                text: _,
                            }) = self
                                .settings
                                .get(setting_id)
                                .map(|setting| &setting.variant_state)
                            {
                                confirmation_message.as_str()
                            } else {
                                ""
                            },
                        )
                        .primary_action(
                            widget::button::suggested(fl!("confirm"))
                                .on_press(Message::ConfirmImportString),
                        )
                        .secondary_action(
                            widget::button::text(fl!("cancel")).on_press(Message::CancelDialog),
                        )
                        .into(),
                })
            })
    }

    pub fn view(&self) -> Element<'_, Message> {
        let info = product_catalog::product_info(self.device.model());
        let connection_status = *self.device.connection_status().borrow();
        let is_connected = matches!(connection_status, ConnectionStatus::Connected);

        let rtl = rtl::is_rtl();
        let device_banner = widget::container(
            rtl::dir_row(
                vec![
                    widget::container(product_catalog::product_visual(self.device.model(), 60.0))
                        .width(Length::Fixed(72.0))
                        .height(Length::Fixed(72.0))
                        .center(Length::Fixed(72.0))
                        .class(theme::product_stage())
                        .into(),
                    widget::column![
                        widget::text::title2(self.device.model().translate()),
                        rtl::dir_row(
                            vec![
                                widget::container(widget::text::caption(info.model_code))
                                    .padding([3, 10])
                                    .class(theme::accent_pill(theme::CYAN_ACCENT))
                                    .into(),
                                widget::container(widget::text::caption(
                                    info.category.short_label()
                                ))
                                .padding([3, 10])
                                .class(theme::status_pill(false))
                                .into(),
                                widget::container(widget::text::caption(if is_connected {
                                    fl!("active")
                                } else {
                                    fl!("none")
                                }))
                                .padding([3, 10])
                                .class(theme::status_pill(is_connected))
                                .into(),
                            ],
                            rtl,
                        )
                        .spacing(6),
                    ]
                    .spacing(6)
                    .align_x(rtl::align_start(rtl))
                    .width(Length::Fill)
                    .into(),
                    widget::button::standard(fl!("device-list"))
                        .leading_icon(widget::icon::from_name(rtl::back_icon(rtl)))
                        .on_press(Message::Disconnect)
                        .into(),
                ],
                rtl,
            )
            .spacing(16)
            .align_y(cosmic::iced::alignment::Vertical::Center),
        )
        .padding([16, 20])
        .width(Length::Fill)
        .class(theme::showcase_card());

        let body: Element<'_, Message> =
            if let Some(custom_category) = self.nav_model.active_data::<CustomCategory>() {
                match custom_category {
                    CustomCategory::QuickPresets => self.quick_presets_model.view().map(Into::into),
                    CustomCategory::LegacyEqualizerMigration => {
                        if let Some(model) = &self.legacy_equalizer_migration {
                            model.view().map(Message::LegacyMigration)
                        } else {
                            widget::text("unreachable").into()
                        }
                    }
                }
            } else if let Some(category_id) = self.nav_model.active_data::<CategoryId>() {
                self.view_settings(category_id)
            } else {
                widget::space().into()
            };

        widget::column![device_banner, body]
            .spacing(14)
            .width(Length::Fill)
            .height(Length::Fill)
            .into()
    }

    fn current_live_equalizer(&self) -> Option<(settings::Equalizer, Vec<i16>)> {
        if let Some(SettingUiState {
            variant_state: SettingVariantUiState::Equalizer { setting, value, .. },
            ..
        }) = self.settings.get(&SettingId::VolumeAdjustments)
        {
            return Some((setting.clone(), value.clone()));
        }
        if let Some(Setting::Equalizer {
            setting,
            read_only: _,
            value,
        }) = self.throttle.setting(&SettingId::VolumeAdjustments)
        {
            return Some((setting, value));
        }
        None
    }

    fn validate_eq_share_code(&mut self) {
        let trimmed = self.eq_share_input.trim();
        if trimmed.is_empty() {
            self.eq_share_preview = None;
            return;
        }
        let decoded = match eq_sharing::decode_eq_code(trimmed) {
            Ok(d) => d,
            Err(err) => {
                self.eq_share_preview = Some(Err(err.to_string()));
                return;
            }
        };
        let Some((device_eq, _)) = self.current_live_equalizer() else {
            self.eq_share_preview = Some(Err(fl!("eq-not-available")));
            return;
        };
        match eq_sharing::adapt_to_device(&decoded, &device_eq) {
            Ok(adapted) => self.eq_share_preview = Some(Ok((decoded, adapted))),
            Err(err) => self.eq_share_preview = Some(Err(err.to_string())),
        }
    }

    fn view_equalizer_import_export<'a>(
        &'a self,
        _category_id: &'a CategoryId,
    ) -> Element<'a, Message> {
        use cosmic::{Apply, iced::alignment};

        let rtl = rtl::is_rtl();
        let mut stack = widget::column![widget::text::title3(fl!("eq-sharing-title"))]
            .spacing(16)
            .width(Length::Fill);

        if let Some((is_err, status_msg)) = &self.eq_share_status {
            let accent = if *is_err {
                cosmic::iced::Color::from_rgb(0.937, 0.267, 0.267)
            } else {
                theme::SUCCESS_GREEN
            };
            let icon_name = if *is_err {
                "dialog-error-symbolic"
            } else {
                "emblem-ok-symbolic"
            };
            stack = stack.push(
                widget::container(
                    rtl::dir_row(
                        vec![
                            widget::icon::from_name(icon_name).size(18).into(),
                            widget::text::body(status_msg.as_str())
                                .width(Length::Fill)
                                .into(),
                        ],
                        rtl,
                    )
                    .spacing(10)
                    .align_y(alignment::Vertical::Center),
                )
                .padding([12, 16])
                .width(Length::Fill)
                .class(theme::accent_pill(accent)),
            );
        }

        let live_eq = self.current_live_equalizer();

        // Card 1: Copy Current EQ
        let copy_card = if let Some((eq_setting, eq_values)) = &live_eq {
            let band_summary = eq_values
                .iter()
                .map(|&v| {
                    let s = equalizer_line::format_db(v, eq_setting.fraction_digits);
                    if v > 0 { format!("+{s}") } else { s }
                })
                .collect::<Vec<_>>()
                .join("  •  ");

            let mut copy_col = widget::column![
                rtl::dir_row(
                    vec![
                        widget::icon::from_name("edit-copy-symbolic")
                            .size(22)
                            .into(),
                        widget::column![
                            widget::text::title4(fl!("eq-sharing-copy-title")),
                            widget::text::caption(fl!("eq-sharing-copy-desc")),
                        ]
                        .spacing(3)
                        .align_x(rtl::align_start(rtl))
                        .width(Length::Fill)
                        .into(),
                        widget::container(widget::text::caption("MAEQ v1"))
                            .padding([3, 10])
                            .class(theme::accent_pill(theme::CYAN_ACCENT))
                            .into(),
                    ],
                    rtl,
                )
                .spacing(12)
                .align_y(alignment::Vertical::Center),
                widget::container(widget::text::caption(band_summary))
                    .padding([8, 12])
                    .width(Length::Fill)
                    .class(theme::glass_card()),
                rtl::dir_row(
                    vec![
                        widget::button::custom(
                            rtl::dir_row(
                                vec![
                                    widget::icon::from_name("edit-copy-symbolic")
                                        .size(16)
                                        .into(),
                                    widget::text::body(fl!("copy-current-eq")).into(),
                                ],
                                rtl,
                            )
                            .spacing(8)
                            .align_y(alignment::Vertical::Center),
                        )
                        .class(theme::primary_glow_button())
                        .padding([11, 22])
                        .on_press(Message::CopyCurrentEqCode)
                        .into(),
                    ],
                    rtl,
                ),
            ]
            .spacing(12);

            if let Some(code) = &self.last_copied_eq_code {
                copy_col = copy_col.push(
                    widget::container(widget::text::monotext(code.as_str()))
                        .padding([10, 14])
                        .width(Length::Fill)
                        .class(theme::glass_card()),
                );
            }

            copy_col
                .apply(widget::container)
                .padding([18, 20])
                .width(Length::Fill)
                .class(theme::showcase_card())
        } else {
            widget::container(widget::text::body(fl!("eq-not-available")))
                .padding(18)
                .width(Length::Fill)
                .class(theme::glass_card())
        };
        stack = stack.push(copy_card);

        // Card 2: Apply EQ Code
        let mut apply_col = widget::column![
            rtl::dir_row(
                vec![
                    widget::icon::from_name("edit-paste-symbolic")
                        .size(22)
                        .into(),
                    widget::column![
                        widget::text::title4(fl!("eq-sharing-apply-title")),
                        widget::text::caption(fl!("eq-sharing-apply-desc")),
                    ]
                    .spacing(3)
                    .align_x(rtl::align_start(rtl))
                    .width(Length::Fill)
                    .into(),
                ],
                rtl,
            )
            .spacing(12)
            .align_y(alignment::Vertical::Center),
            widget::text_input(fl!("eq-code-placeholder"), &self.eq_share_input)
                .on_input(Message::SetEqShareInput)
                .on_submit(|_| Message::ValidateEqCode)
                .width(Length::Fill),
            rtl::dir_row(
                vec![
                    widget::button::standard(fl!("paste-from-clipboard"))
                        .leading_icon(widget::icon::from_name("edit-paste-symbolic"))
                        .on_press(Message::PasteEqCodeFromClipboard)
                        .into(),
                    widget::button::standard(fl!("validate"))
                        .on_press(Message::ValidateEqCode)
                        .into(),
                    widget::button::standard(fl!("clear"))
                        .on_press(Message::ClearEqCode)
                        .into(),
                ],
                rtl,
            )
            .spacing(10)
            .align_y(alignment::Vertical::Center),
        ]
        .spacing(12);

        if let Some(preview_res) = &self.eq_share_preview {
            match preview_res {
                Ok((decoded, adapted)) => {
                    if let Some((eq_setting, _)) = &live_eq {
                        let preview_eq = settings::Equalizer {
                            band_hz: Cow::Owned(decoded.band_hz.clone()),
                            fraction_digits: eq_setting.fraction_digits,
                            min: eq_setting.min,
                            max: eq_setting.max,
                        };
                        let preview_pills = adapted
                            .iter()
                            .zip(decoded.band_hz.iter())
                            .map(|(&val, &hz)| {
                                let db_str =
                                    equalizer_line::format_db(val, eq_setting.fraction_digits);
                                let db_lbl = if val > 0 {
                                    format!("+{db_str}")
                                } else {
                                    db_str
                                };
                                widget::container(widget::text::caption(format!(
                                    "{hz}Hz: {db_lbl}"
                                )))
                                .padding([3, 8])
                                .class(theme::status_pill(val != 0))
                                .into()
                            })
                            .collect::<Vec<Element<'_, Message>>>();

                        apply_col = apply_col.push(
                            widget::column![
                                rtl::dir_row(
                                    vec![
                                        widget::text::heading(fl!("eq-preview-title"))
                                            .width(Length::Fill)
                                            .into(),
                                        widget::container(widget::text::caption(fl!(
                                            "eq-compatible-badge"
                                        )))
                                        .padding([3, 10])
                                        .class(theme::accent_pill(theme::SUCCESS_GREEN))
                                        .into(),
                                    ],
                                    rtl,
                                )
                                .align_y(alignment::Vertical::Center),
                                widget::canvas(equalizer_line::EqualizerLine::from_setting(
                                    &preview_eq,
                                    adapted.clone(),
                                ))
                                .width(Length::Fill)
                                .height(Length::Fixed(140.0)),
                                widget::scrollable(widget::row(preview_pills).spacing(6))
                                    .direction(
                                        cosmic::iced::widget::scrollable::Direction::Horizontal(
                                            cosmic::iced::widget::scrollable::Scrollbar::hidden(),
                                        ),
                                    ),
                                widget::button::custom(
                                    rtl::dir_row(
                                        vec![
                                            widget::icon::from_name("audio-headphones-symbolic")
                                                .size(16)
                                                .into(),
                                            widget::text::body(fl!("apply-to-headphones")).into(),
                                        ],
                                        rtl,
                                    )
                                    .spacing(8)
                                    .align_y(alignment::Vertical::Center),
                                )
                                .class(theme::primary_glow_button())
                                .padding([11, 22])
                                .on_press(Message::ApplyDecodedEqCode),
                            ]
                            .spacing(12)
                            .apply(widget::container)
                            .padding(14)
                            .width(Length::Fill)
                            .class(theme::glass_card()),
                        );
                    }
                }
                Err(err) => {
                    apply_col = apply_col.push(
                        widget::container(widget::text::body(err.as_str()))
                            .padding([10, 14])
                            .width(Length::Fill)
                            .class(theme::accent_pill(cosmic::iced::Color::from_rgb(
                                0.937, 0.267, 0.267,
                            ))),
                    );
                }
            }
        }

        let apply_card = apply_col
            .apply(widget::container)
            .padding([18, 20])
            .width(Length::Fill)
            .class(theme::studio_panel());
        stack = stack.push(apply_card);

        widget::scrollable(stack.padding([4, 4]))
            .width(Length::Fill)
            .into()
    }

    fn view_settings<'a>(&'a self, category_id: &'a CategoryId) -> Element<'a, Message> {
        if *category_id == CategoryId::DeviceInformation {
            return widget::responsive(move |size| {
                let cols = if size.width >= 680.0 { 2 } else { 1 };
                let mut col = widget::column![widget::text::title3(category_id.translate())]
                    .spacing(14)
                    .width(Length::Fill);
                let mut grid = widget::column![].spacing(12).width(Length::Fill);
                let owned_cards: Vec<Element<'a, Message>> = self
                    .settings_order
                    .iter()
                    .filter_map(|setting_id| {
                        let setting_ui_state = self.settings.get(setting_id)?;
                        match self.view_setting(category_id, setting_ui_state) {
                            SettingDisplayKind::Single(el) => Some(el),
                            _ => None,
                        }
                    })
                    .collect();
                let mut iter = owned_cards.into_iter();
                loop {
                    let mut row = widget::row::with_capacity(cols)
                        .spacing(12)
                        .width(Length::Fill);
                    let mut count = 0;
                    for card in iter.by_ref().take(cols) {
                        row = row.push(card);
                        count += 1;
                    }
                    if count == 0 {
                        break;
                    }
                    for _ in count..cols {
                        row = row.push(widget::space::horizontal().width(Length::Fill));
                    }
                    grid = grid.push(row);
                }
                col = col.push(grid);
                widget::scrollable(col.padding([4, 4])).into()
            })
            .into();
        }

        if *category_id == CategoryId::EqualizerImportExport {
            return self.view_equalizer_import_export(category_id);
        }

        if *category_id == CategoryId::SoundModes || *category_id == CategoryId::Equalizer {
            let mut stack = widget::column![widget::text::title3(category_id.translate())]
                .spacing(14)
                .width(Length::Fill);
            let mut extra_section = widget::settings::section();
            let mut has_extra = false;
            for setting_id in &self.settings_order {
                let Some(setting_ui_state) = self.settings.get(setting_id) else {
                    tracing::error!("setting id {setting_id} is missing ui state");
                    continue;
                };
                match self.view_setting(category_id, setting_ui_state) {
                    SettingDisplayKind::Single(element) => {
                        stack = stack.push(element);
                    }
                    SettingDisplayKind::Vec(elements) => {
                        for el in elements {
                            stack = stack.push(el);
                        }
                    }
                    SettingDisplayKind::ListButton(list_button) => {
                        has_extra = true;
                        extra_section = extra_section.add(list_button);
                    }
                    SettingDisplayKind::ListButtonVec(list_buttons) => {
                        has_extra = true;
                        extra_section = extra_section.extend(list_buttons);
                    }
                }
            }
            if has_extra {
                stack = stack.push(extra_section);
            }
            return widget::scrollable(stack.padding([4, 4]))
                .width(Length::Fill)
                .into();
        }

        let mut section = widget::settings::section().title(category_id.translate());
        for setting_id in &self.settings_order {
            let Some(setting_ui_state) = self.settings.get(setting_id) else {
                tracing::error!("setting id {setting_id} is missing ui state");
                continue;
            };
            match self.view_setting(category_id, setting_ui_state) {
                SettingDisplayKind::Single(element) => {
                    section = section.add(element);
                }
                SettingDisplayKind::Vec(elements) => {
                    section = section.extend(elements);
                }
                SettingDisplayKind::ListButton(list_button) => {
                    section = section.add(list_button);
                }
                SettingDisplayKind::ListButtonVec(list_buttons) => {
                    section = section.extend(list_buttons);
                }
            }
        }

        widget::scrollable(section).into()
    }

    fn view_setting<'a>(
        &'a self,
        category_id: &'a CategoryId,
        setting: &'a SettingUiState,
    ) -> SettingDisplayKind<'a, Message> {
        let setting_id = setting.setting_id;
        let translated_name = Cow::Borrowed(setting.translated_name.as_str());
        match &setting.variant_state {
            SettingVariantUiState::Toggle { value } => {
                controls::toggle(translated_name, *value, move |new_value| {
                    Message::SetSetting(setting_id, new_value.into())
                })
                .into()
            }
            SettingVariantUiState::I32Range { setting, value } => {
                controls::i32_range(translated_name, setting.clone(), *value, move |new_value| {
                    Message::SetSetting(setting_id, new_value.into())
                })
                .into()
            }
            SettingVariantUiState::Select { setting, value } => {
                if *category_id == CategoryId::SoundModes {
                    controls::mode_selector_cards(translated_name, setting, value, move |value| {
                        Message::SetSetting(setting_id, Cow::from(value.to_owned()).into())
                    })
                    .into()
                } else {
                    controls::select(translated_name, setting, value, move |value| {
                        Message::SetSetting(setting_id, Cow::from(value.to_owned()).into())
                    })
                    .into()
                }
            }
            SettingVariantUiState::OptionalSelect { setting, value }
            | SettingVariantUiState::PresetEqualizerProfileSelect {
                select: setting,
                value,
                ..
            } => controls::optional_select(
                translated_name,
                setting,
                value.as_deref(),
                move |value| {
                    Message::SetSetting(
                        setting_id,
                        value.map(ToOwned::to_owned).map(Cow::from).into(),
                    )
                },
            )
            .into(),
            SettingVariantUiState::ModifiableSelect { setting, value } => {
                controls::modifiable_select(
                    translated_name,
                    setting,
                    value.as_deref(),
                    move |value| {
                        Message::SetSetting(setting_id, Cow::from(value.to_owned()).into())
                    },
                    Message::ShowModifiableSelectAddDialog(setting_id),
                    Message::ShowModifiableSelectRemoveDialog(setting_id),
                )
                .into()
            }
            SettingVariantUiState::MultiSelect { setting, values } => {
                controls::multi_select(translated_name, setting, values, move |values| {
                    Message::SetSetting(setting_id, values.into())
                })
                .into()
            }
            SettingVariantUiState::MultiSelectWithRemove { setting, values } => {
                controls::multi_select_with_remove(
                    translated_name,
                    setting,
                    values,
                    move |values| Message::SetSetting(setting_id, values.into()),
                    |option| {
                        Message::SetSetting(
                            setting_id,
                            Value::MultiSelectWithRemoveCommand(
                                settings::MultiSelectWithRemoveCommand::Remove(option),
                            ),
                        )
                    },
                )
                .into()
            }
            SettingVariantUiState::Equalizer {
                setting,
                read_only,
                value,
            } => {
                let anim_values = self
                    .eq_anim_values
                    .get(&setting_id)
                    .filter(|anim| anim.len() == value.len())
                    .cloned()
                    .unwrap_or_else(|| value.iter().map(|&v| f32::from(v)).collect());

                let mut header_row = widget::row![
                    widget::text::heading(translated_name),
                    widget::space::horizontal().width(Length::Fill),
                ]
                .spacing(10)
                .align_y(cosmic::iced::alignment::Vertical::Center);

                if !read_only {
                    let flat_values = vec![0i16; setting.band_hz.len()];
                    header_row = header_row.push(
                        widget::button::standard("0.0 dB")
                            .leading_icon(widget::icon::from_name("edit-undo-symbolic"))
                            .on_press(Message::SetSetting(setting_id, flat_values.into())),
                    );
                }

                let curve_preview = widget::container(
                    widget::column![
                        header_row,
                        widget::canvas(equalizer_line::EqualizerLine::from_setting_f32(
                            setting,
                            anim_values,
                        ))
                        .width(Length::Fill)
                        .height(Length::Fixed(210.0)),
                    ]
                    .spacing(10),
                )
                .padding(16)
                .width(Length::Fill)
                .class(theme::studio_panel());

                if !read_only {
                    vec![
                        Element::from(curve_preview),
                        controls::studio_equalizer_bands(setting, value, move |index, value| {
                            Message::SetEqualizerBand(setting_id, index, value)
                        }),
                    ]
                    .into()
                } else {
                    vec![Element::from(curve_preview)].into()
                }
            }
            SettingVariantUiState::Information { translated_value } => controls::information(
                translated_name,
                Cow::Borrowed(translated_value),
                Message::CopyToClipboard(translated_value.to_owned()),
            )
            .into(),
            SettingVariantUiState::ImportString {
                text,
                confirmation_message: _,
            } => controls::import_string(
                translated_name,
                Cow::Borrowed(text),
                move |text| Message::SetImportString(setting_id, text),
                move |text| Message::AskConfirmImportString(setting_id, Cow::from(text).into()),
            )
            .into(),
            SettingVariantUiState::HueColorPicker { hue } => {
                controls::hue_color_picker(translated_name, *hue, move |new_hue| {
                    Message::SetSetting(setting_id, new_hue.into())
                })
                .into()
            }
            SettingVariantUiState::Action => controls::action(
                translated_name,
                Message::SetSetting(setting_id, true.into()),
            )
            .into(),
            SettingVariantUiState::TimeOfDay {
                minutes_after_midnight,
                hour_text,
                minute_text,
            } => controls::time_of_day(controls::TimeOfDayParams {
                name: translated_name,
                maybe_is_pm: Some(minutes_after_midnight.is_pm()),
                hour_text: hour_text.as_ref().map_or_else(
                    || Cow::Owned(minutes_after_midnight.twelve_hour().to_string()),
                    |text| Cow::Borrowed(text.as_str()),
                ),
                minute_text: minute_text.as_ref().map_or_else(
                    || Cow::Owned(format!("{:02}", minutes_after_midnight.minute())),
                    |text| Cow::Borrowed(text.as_str()),
                ),
                on_hour_change: move |hour| Message::SetTimeTwelveHour(setting_id, hour),
                on_minute_change: move |minute| Message::SetTimeMinute(setting_id, minute),
                on_pm_change: move |is_pm| Message::SetTimePm(setting_id, is_pm),
                on_refresh: Message::RefreshTimeTwelveHour(setting_id),
            })
            .into(),
        }
    }

    pub fn context_drawer(&self) -> Option<ContextDrawer<'_, Message>> {
        if matches!(
            self.nav_model.active_data(),
            Some(CustomCategory::QuickPresets)
        ) {
            self.quick_presets_model
                .context_drawer()
                .map(|context_drawer| context_drawer.map(Into::into))
        } else {
            None
        }
    }

    pub fn update(&mut self, message: Message) -> Action {
        match message {
            Message::QuickPresets(inner) => match self.quick_presets_model.update(inner) {
                quick_presets::Action::Warning(text) => Action::Warning(text),
                quick_presets::Action::None => Action::None,
                quick_presets::Action::Task(task) => Action::Task(task.map(Into::into)),
                quick_presets::Action::FocusTextInput(id) => Action::FocusTextInput(id),
            },
            Message::SetSetting(setting_id, value) => self.set_setting(setting_id, value),
            Message::SetTimeTwelveHour(setting_id, new_hour_text) => {
                let maybe_value = if new_hour_text.len() <= 2
                    && let Some(setting) = self.settings.get_mut(&setting_id)
                    && let SettingVariantUiState::TimeOfDay {
                        minutes_after_midnight,
                        hour_text,
                        minute_text,
                    } = &mut setting.variant_state
                {
                    *minute_text = None;
                    if let Ok(hour) = new_hour_text.parse() {
                        *minutes_after_midnight = minutes_after_midnight.with_twelve_hour(hour);
                        // If hour is out of range and gets clamped, update the text to match
                        *hour_text =
                            (hour == minutes_after_midnight.twelve_hour()).then_some(new_hour_text);
                        Some(minutes_after_midnight.0.into())
                    } else if new_hour_text.is_empty() {
                        *hour_text = Some(new_hour_text);
                        None
                    } else {
                        *hour_text = None;
                        None
                    }
                } else {
                    None
                };
                if let Some(value) = maybe_value {
                    self.set_setting(setting_id, value)
                } else {
                    Action::None
                }
            }
            Message::SetTimeMinute(setting_id, new_minute_text) => {
                let maybe_value = if new_minute_text.len() <= 2
                    && let Some(setting) = self.settings.get_mut(&setting_id)
                    && let SettingVariantUiState::TimeOfDay {
                        minutes_after_midnight,
                        hour_text,
                        minute_text,
                    } = &mut setting.variant_state
                {
                    *hour_text = None;
                    if let Ok(minute) = new_minute_text.parse() {
                        *minutes_after_midnight = minutes_after_midnight.with_minute(minute);
                        // If minute is out of range and gets clamped, update the text to match
                        *minute_text =
                            (minute == minutes_after_midnight.minute()).then_some(new_minute_text);
                        Some(minutes_after_midnight.0.into())
                    } else if new_minute_text.is_empty() {
                        *minute_text = Some(new_minute_text);
                        None
                    } else {
                        *minute_text = None;
                        None
                    }
                } else {
                    None
                };
                // outside of the if statement to avoid double mutable borrow
                if let Some(value) = maybe_value {
                    self.set_setting(setting_id, value)
                } else {
                    Action::None
                }
            }
            Message::SetTimePm(setting_id, is_pm) => {
                let maybe_value = if let Some(setting) = self.settings.get_mut(&setting_id)
                    && let SettingVariantUiState::TimeOfDay {
                        minutes_after_midnight,
                        hour_text,
                        minute_text,
                    } = &mut setting.variant_state
                {
                    *minutes_after_midnight = minutes_after_midnight.with_pm(is_pm);
                    *hour_text = None;
                    *minute_text = None;
                    Some(minutes_after_midnight.0.into())
                } else {
                    None
                };

                if let Some(value) = maybe_value {
                    self.set_setting(setting_id, value)
                } else {
                    Action::None
                }
            }
            Message::RefreshTimeTwelveHour(setting_id) => {
                if let Some(setting) = self.settings.get_mut(&setting_id)
                    && let SettingVariantUiState::TimeOfDay {
                        hour_text,
                        minute_text,
                        ..
                    } = &mut setting.variant_state
                {
                    *hour_text = None;
                    *minute_text = None;
                }
                Action::None
            }
            Message::SetEqualizerBand(setting_id, index, new_value) => {
                if let Some(Setting::Equalizer {
                    setting: _,
                    read_only: _,
                    value: values,
                }) = self.throttle.setting(&setting_id)
                {
                    let mut new_values = values.clone();
                    new_values[index as usize] = new_value;
                    let maybe_task = self.throttle.set_setting(setting_id, new_values.into());
                    _ = self.refresh_settings();
                    maybe_task.map_or(Action::None, |task| Action::Task(task.map(Into::into)))
                } else {
                    Action::None
                }
            }
            Message::RefreshSettings => Action::Task(self.refresh_settings()),
            Message::Warning(message) => Action::Warning(message),
            Message::CancelDialog => {
                self.dialog = None;
                Action::None
            }
            Message::ShowModifiableSelectAddDialog(setting_id) => {
                self.dialog = Some(Dialog::ModifiableSelectAdd(setting_id, String::new()));
                Action::FocusTextInput(widget::Id::new(
                    "modifiable-select-dialog-add-item-text-input",
                ))
            }
            Message::ShowModifiableSelectRemoveDialog(setting_id) => {
                let selected_item = self.settings.get(&setting_id).and_then(|item| {
                    if let SettingVariantUiState::ModifiableSelect { setting: _, value } =
                        &item.variant_state
                    {
                        value.to_owned()
                    } else {
                        None
                    }
                });
                if let Some(selected_item) = selected_item {
                    self.dialog = Some(Dialog::ModifiableSelectRemove(setting_id, selected_item));
                } else {
                    tracing::error!(
                        r#"tried to open modifiable select remove dialog for {setting_id:?}, but selected item is None.
                        current settings: {:?}
                        "#,
                        self.settings,
                    );
                }
                Action::None
            }
            Message::ModifiableSelectAddDialogSetName(new_name) => {
                if let Some(Dialog::ModifiableSelectAdd(_setting_id, name)) = &mut self.dialog {
                    *name = new_name;
                }
                Action::None
            }
            Message::ModifiableSelectAddDialogSubmit(override_name) => {
                if let Some(Dialog::ModifiableSelectAdd(setting_id, name)) = self.dialog.take() {
                    let name = override_name.unwrap_or(name);

                    let device = self.device.clone();
                    Action::Task(
                        Task::future(async move {
                            device
                                .set_setting_values(vec![(
                                    setting_id,
                                    Value::ModifiableSelectCommand(
                                        settings::ModifiableSelectCommand::Add(name.into()),
                                    ),
                                )])
                                .await
                                .map_err(handle_soft_error!())?;
                            Ok(Message::RefreshSettings)
                        })
                        .map(coalesce_result),
                    )
                } else {
                    Action::None
                }
            }
            Message::ModifiableSelectRemoveDialogSubmit => {
                if let Some(Dialog::ModifiableSelectRemove(setting_id, name)) = self.dialog.take() {
                    let device = self.device.clone();
                    Action::Task(
                        Task::future(async move {
                            device
                                .set_setting_values(vec![(
                                    setting_id,
                                    Value::ModifiableSelectCommand(
                                        settings::ModifiableSelectCommand::Remove(name),
                                    ),
                                )])
                                .await
                                .map_err(handle_soft_error!())?;
                            Ok(Message::RefreshSettings)
                        })
                        .map(coalesce_result),
                    )
                } else {
                    Action::None
                }
            }
            Message::AddLegacyEqualizerMigrationPage(profiles) => {
                self.legacy_equalizer_migration = Some(LegacyMigrationModel::new(profiles));
                self.nav_model
                    .insert()
                    .text(fl!("legacy-equalizer-profile-migration"))
                    .data(CustomCategory::LegacyEqualizerMigration);

                Action::None
            }
            Message::None => Action::None,
            Message::LegacyMigration(message) => match message {
                legacy_migration::Message::Migrate(name, volume_adjustments) => {
                    let device = self.device.to_owned();
                    Action::Task(
                        Task::<anyhow::Result<Message>>::future(async move {
                            openscq30_v1_migration::migrate_legacy_profile(
                                device.as_ref(),
                                name,
                                volume_adjustments,
                            )
                            .await?;
                            Ok(Message::RefreshSettings)
                        })
                        .map(|r| r.map_err(handle_soft_error!()))
                        .map(coalesce_result),
                    )
                }
            },
            Message::CopyToClipboard(text) => Action::Task(cosmic::iced::clipboard::write(text)),
            Message::SetImportString(setting_id, new_text) => {
                if let Some(setting) = self.settings.get_mut(&setting_id)
                    && let SettingVariantUiState::ImportString { text, .. } =
                        &mut setting.variant_state
                {
                    *text = new_text;
                }
                Action::None
            }
            Message::AskConfirmImportString(setting_id, import_text) => {
                self.dialog = Some(Dialog::ImportStringConfirm(setting_id, import_text));
                Action::None
            }
            Message::ConfirmImportString => {
                if let Some(Dialog::ImportStringConfirm(setting_id, text)) = self.dialog.take() {
                    if let Some(setting) = self.settings.get_mut(&setting_id)
                        && let SettingVariantUiState::ImportString { text, .. } =
                            &mut setting.variant_state
                    {
                        *text = String::new();
                    }
                    let device = self.device.clone();
                    Action::Task(
                        Task::future(async move {
                            device
                                .set_setting_values(vec![(setting_id, Cow::from(text).into())])
                                .await
                                .map_err(handle_soft_error!())?;
                            Ok(Message::RefreshSettings)
                        })
                        .map(coalesce_result),
                    )
                } else {
                    Action::None
                }
            }
            Message::Throttle(message) => match self.throttle.update(message) {
                throttle::Action::Task(task) => Action::Task(task.map(Into::into)),
                throttle::Action::Error(err) => Action::Task(Task::done(handle_soft_error!()(err))),
                throttle::Action::None => Action::None,
            },
            Message::TickAnimation => {
                for (id, anim) in &mut self.eq_anim_values {
                    if let Some(SettingUiState {
                        variant_state: SettingVariantUiState::Equalizer { value, .. },
                        ..
                    }) = self.settings.get(id)
                        && anim.len() == value.len()
                    {
                        for (a, &t) in anim.iter_mut().zip(value.iter()) {
                            let target = f32::from(t);
                            let diff = target - *a;
                            if diff.abs() <= 0.05 {
                                *a = target;
                            } else {
                                *a += diff * 0.30;
                            }
                        }
                    }
                }
                Action::None
            }
            Message::Disconnect => Action::Disconnect,
            Message::CopyCurrentEqCode => {
                if let Some((setting, values)) = self.current_live_equalizer() {
                    match eq_sharing::encode_eq_code(&setting, &values) {
                        Ok(code) => {
                            self.last_copied_eq_code = Some(code.clone());
                            self.eq_share_status = Some((false, fl!("eq-code-copied")));
                            Action::Task(cosmic::iced::clipboard::write(code))
                        }
                        Err(err) => {
                            self.eq_share_status = Some((true, err.to_string()));
                            Action::None
                        }
                    }
                } else {
                    self.eq_share_status = Some((true, fl!("eq-not-available")));
                    Action::None
                }
            }
            Message::SetEqShareInput(input) => {
                self.eq_share_input = input;
                self.eq_share_status = None;
                self.validate_eq_share_code();
                Action::None
            }
            Message::PasteEqCodeFromClipboard => {
                Action::Task(cosmic::iced::clipboard::read().map(Message::EqCodePasted))
            }
            Message::EqCodePasted(maybe_text) => {
                if let Some(text) = maybe_text {
                    self.eq_share_input = text.trim().to_string();
                    self.eq_share_status = None;
                    self.validate_eq_share_code();
                }
                Action::None
            }
            Message::ValidateEqCode => {
                self.validate_eq_share_code();
                Action::None
            }
            Message::ClearEqCode => {
                self.eq_share_input.clear();
                self.eq_share_preview = None;
                self.eq_share_status = None;
                Action::None
            }
            Message::ApplyDecodedEqCode => {
                if let Some(Ok((_, adapted_values))) = &self.eq_share_preview {
                    let values = adapted_values.clone();
                    self.eq_share_status = Some((false, fl!("eq-code-applied")));
                    self.set_setting(SettingId::VolumeAdjustments, values.into())
                } else {
                    Action::None
                }
            }
        }
    }

    fn set_setting(&mut self, setting_id: SettingId, value: Value) -> Action {
        let device = self.device.clone();
        let should_throttle = matches!(
            device.setting(&setting_id),
            Some(
                // throttled because it's implemented as a slider, which would update every tick
                Setting::I32Range { .. }
                    // throttled because it's implemented as a slider, which would update every tick
                    | Setting::HueColorPicker { .. }
                    // throttled so that if the user types both digits of an hour or minute
                    // quickly, we only update once
                    | Setting::TimeOfDay { .. }
            ),
        );
        if should_throttle {
            let maybe_task = self.throttle.set_setting(setting_id, value);
            _ = self.refresh_settings();
            maybe_task.map_or(Action::None, |task| Action::Task(task.map(Into::into)))
        } else {
            Action::Task(
                Task::future(async move {
                    device
                        .set_setting_values(vec![(setting_id, value)])
                        .await
                        .map_err(handle_soft_error!())?;
                    Ok(Message::RefreshSettings)
                })
                .map(coalesce_result),
            )
        }
    }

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
            KeyBindAction::CloseDialog => {
                self.dialog = None;
                self.quick_presets_model.close_dialog();
                Action::None
            }
        }
    }
}

fn labeled_setting_row<'a, M>(
    label: impl Into<Cow<'a, str>> + 'a,
    element: impl Into<Element<'a, M>>,
) -> Element<'a, M>
where
    M: Clone + 'static,
{
    widget::settings::item::builder(label)
        .flex_control(element)
        .into()
}

#[derive(Clone, Copy)]
enum KeyBindAction {
    CloseDialog,
}

fn key_binds() -> HashMap<KeyBind, KeyBindAction> {
    let mut key_binds = HashMap::new();

    key_binds.insert(
        KeyBind {
            modifiers: Vec::new(),
            key: keyboard::Key::Named(keyboard::key::Named::Escape),
        },
        KeyBindAction::CloseDialog,
    );

    key_binds
}
