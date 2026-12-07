use std::{
    borrow::Cow,
    collections::HashSet,
    sync::{Arc, Mutex},
};

use async_trait::async_trait;
use openscq30_lib_has::Has;
use serde::{Deserialize, Serialize};
use strum::IntoEnumIterator;
use tokio::sync::watch;
use tracing::instrument;

use crate::{
    api::settings::{self, SettingId, Value},
    devices::soundcore::common::{
        modules::equalizer::custom_equalizer_profile_store::CustomEqualizerProfileStore,
        settings_manager::{SettingHandler, SettingHandlerError, SettingHandlerResult},
        structures::EqualizerConfiguration,
    },
    i18n::fl,
};

use super::ImportExportSetting;

pub struct ImportExportSettingHandler<
    const CHANNELS: usize,
    const BANDS: usize,
    const MIN_VOLUME: i16,
    const MAX_VOLUME: i16,
    const FRACTION_DIGITS: u8,
> {
    profile_store: Arc<CustomEqualizerProfileStore>,
    profiles_receiver: watch::Receiver<Vec<(String, Vec<i16>)>>,
    selected_profiles: Mutex<HashSet<String>>,
    change_notify: watch::Sender<()>,
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct ExportedCustomProfile<'a> {
    pub name: Cow<'a, str>,
    pub volume_adjustments: Vec<f64>,
}

impl<
    const CHANNELS: usize,
    const BANDS: usize,
    const MIN_VOLUME: i16,
    const MAX_VOLUME: i16,
    const FRACTION_DIGITS: u8,
> ImportExportSettingHandler<CHANNELS, BANDS, MIN_VOLUME, MAX_VOLUME, FRACTION_DIGITS>
{
    #[instrument(skip(profile_store))]
    pub fn new(
        profile_store: Arc<CustomEqualizerProfileStore>,
        change_notify: watch::Sender<()>,
    ) -> Self {
        Self {
            profiles_receiver: profile_store.subscribe(),
            profile_store,
            change_notify,
            selected_profiles: Default::default(),
        }
    }
}

#[async_trait]
impl<
    T,
    const CHANNELS: usize,
    const BANDS: usize,
    const MIN_VOLUME: i16,
    const MAX_VOLUME: i16,
    const FRACTION_DIGITS: u8,
> SettingHandler<T>
    for ImportExportSettingHandler<CHANNELS, BANDS, MIN_VOLUME, MAX_VOLUME, FRACTION_DIGITS>
where
    T: Has<EqualizerConfiguration<CHANNELS, BANDS, MIN_VOLUME, MAX_VOLUME, FRACTION_DIGITS>> + Send,
{
    fn settings(&self) -> Vec<SettingId> {
        ImportExportSetting::iter().map(Into::into).collect()
    }

    fn get(&self, _state: &T, setting_id: &SettingId) -> Option<settings::Setting> {
        let setting = (*setting_id).try_into().ok()?;
        Some(match setting {
            ImportExportSetting::ImportCustomEqualizerProfiles => settings::Setting::ImportString {
                confirmation_message: Some(fl!("import-custom-equalizer-profiles-confirm")),
            },
            ImportExportSetting::ExportCustomEqualizerProfiles => {
                let profile_names = self
                    .profiles_receiver
                    .borrow()
                    .iter()
                    .map(|(name, _)| name)
                    .cloned()
                    .collect::<Vec<_>>();
                let selected_profiles = self.selected_profiles.lock().unwrap();
                settings::Setting::MultiSelect {
                    values: profile_names
                        .iter()
                        .filter(|name| selected_profiles.contains(*name))
                        .cloned()
                        .map(Cow::from)
                        .collect(),
                    setting: settings::Select {
                        options: profile_names.iter().cloned().map(Cow::Owned).collect(),
                        localized_options: profile_names,
                    },
                }
            }
            ImportExportSetting::ExportCustomEqualizerProfilesOutput => {
                let custom_profiles = self.profiles_receiver.borrow();
                let selection = self.selected_profiles.lock().unwrap();
                let exported_profiles = custom_profiles
                    .iter()
                    .filter(|(name, _)| selection.contains(name))
                    .map(|(name, values)| ExportedCustomProfile {
                        name: name.into(),
                        volume_adjustments: values
                            .iter()
                            .map(|i| *i as f64 / 10u32.pow(FRACTION_DIGITS.into()) as f64)
                            .collect(),
                    })
                    .collect::<Vec<_>>();
                let json = serde_json::to_string(&exported_profiles).unwrap();
                settings::Setting::Information {
                    value: json.to_owned(),
                    translated_value: json,
                }
            }
        })
    }

    async fn set(
        &self,
        _state: &mut T,
        setting_id: &SettingId,
        value: Value,
    ) -> SettingHandlerResult<()> {
        let setting = (*setting_id)
            .try_into()
            .expect("already filtered to valid values only by SettingsManager");
        match setting {
            ImportExportSetting::ImportCustomEqualizerProfiles => {
                let json = value.try_as_str()?;
                let exported_profiles: Vec<ExportedCustomProfile> = serde_json::from_str(json)
                    .map_err(|err| SettingHandlerError::Other(Box::new(err)))?;
                if exported_profiles.is_empty() {
                    return Err(SettingHandlerError::Other(Box::new(std::io::Error::new(
                        std::io::ErrorKind::InvalidInput,
                        "no equalizer profiles found in import data",
                    ))));
                }
                let scale = 10u32.pow(FRACTION_DIGITS.into()) as f64;
                let mut profiles = Vec::with_capacity(exported_profiles.len());
                for exported in exported_profiles {
                    let trimmed = exported.name.trim();
                    if trimmed.is_empty() {
                        return Err(SettingHandlerError::Other(Box::new(std::io::Error::new(
                            std::io::ErrorKind::InvalidInput,
                            "equalizer profile name cannot be empty",
                        ))));
                    }
                    if exported.volume_adjustments.len() != BANDS {
                        return Err(SettingHandlerError::Other(Box::new(std::io::Error::new(
                            std::io::ErrorKind::InvalidInput,
                            format!(
                                "profile '{}' has {} bands, expected {}",
                                trimmed,
                                exported.volume_adjustments.len(),
                                BANDS
                            ),
                        ))));
                    }
                    let mut scaled = Vec::with_capacity(BANDS);
                    for adj in exported.volume_adjustments {
                        if !adj.is_finite() {
                            return Err(SettingHandlerError::Other(Box::new(std::io::Error::new(
                                std::io::ErrorKind::InvalidInput,
                                format!("profile '{}' contains non-finite dB value", trimmed),
                            ))));
                        }
                        let val = (adj * scale).round() as i16;
                        if val < MIN_VOLUME || val > MAX_VOLUME {
                            return Err(SettingHandlerError::Other(Box::new(std::io::Error::new(
                                std::io::ErrorKind::InvalidInput,
                                format!(
                                    "profile '{}' has out-of-range value ({val}, expected {MIN_VOLUME}..={MAX_VOLUME})",
                                    trimmed
                                ),
                            ))));
                        }
                        scaled.push(val);
                    }
                    profiles.push((trimmed.to_string(), scaled));
                }
                self.profile_store.bulk_upsert(profiles).await?;
                self.change_notify.send_replace(());
            }
            ImportExportSetting::ExportCustomEqualizerProfiles => {
                let values = value.try_into_string_vec()?;
                *self.selected_profiles.lock().unwrap() =
                    values.into_iter().map(|cow| cow.into_owned()).collect();
                self.change_notify.send_replace(());
            }
            ImportExportSetting::ExportCustomEqualizerProfilesOutput => {
                return Err(SettingHandlerError::ReadOnly);
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use std::{borrow::Cow, sync::Arc};

    use openscq30_lib_has::Has;
    use tokio::sync::watch;

    use crate::{
        api::settings::{Setting, SettingId},
        devices::{
            DeviceModel,
            soundcore::common::{
                modules::equalizer::custom_equalizer_profile_store::CustomEqualizerProfileStore,
                settings_manager::SettingHandler, structures::EqualizerConfiguration,
            },
        },
        storage::OpenSCQ30Database,
    };

    use super::ImportExportSettingHandler;

    struct DummyState {
        eq: EqualizerConfiguration<1, 8, -120, 120, 1>,
    }

    impl Has<EqualizerConfiguration<1, 8, -120, 120, 1>> for DummyState {
        fn get(&self) -> &EqualizerConfiguration<1, 8, -120, 120, 1> {
            &self.eq
        }

        fn get_mut(&mut self) -> &mut EqualizerConfiguration<1, 8, -120, 120, 1> {
            &mut self.eq
        }
    }

    async fn make_handler() -> (
        ImportExportSettingHandler<1, 8, -120, 120, 1>,
        Arc<CustomEqualizerProfileStore>,
        DummyState,
    ) {
        let db = Arc::new(OpenSCQ30Database::new_in_memory().await.unwrap());
        let (tx, _rx) = watch::channel(());
        let store = Arc::new(
            CustomEqualizerProfileStore::new(db, DeviceModel::SoundcoreA3040, tx.clone()).await,
        );
        let handler = ImportExportSettingHandler::new(store.clone(), tx);
        let state = DummyState {
            eq: EqualizerConfiguration::default(),
        };
        (handler, store, state)
    }

    fn get_profile(store: &CustomEqualizerProfileStore, name: &str) -> Option<Vec<i16>> {
        store
            .subscribe()
            .borrow()
            .iter()
            .find(|(n, _)| n == name)
            .map(|(_, v)| v.clone())
    }

    #[tokio::test]
    async fn import_export_round_trip_and_preserves_existing_on_failure() {
        let (handler, store, mut state) = make_handler().await;

        let valid_json = r#"[
            {"name": "Bass Boost", "volumeAdjustments": [4.0, 3.0, 1.5, 0.0, 0.0, 0.5, 1.0, 1.5]},
            {"name": "Vocal", "volumeAdjustments": [-1.0, -0.5, 1.0, 2.5, 3.0, 2.0, 1.0, 0.0]}
        ]"#;
        handler
            .set(
                &mut state,
                &SettingId::ImportCustomEqualizerProfiles,
                valid_json.into(),
            )
            .await
            .unwrap();

        assert_eq!(
            get_profile(&store, "Bass Boost").as_deref(),
            Some(&[40, 30, 15, 0, 0, 5, 10, 15][..])
        );
        assert_eq!(
            get_profile(&store, "Vocal").as_deref(),
            Some(&[-10, -5, 10, 25, 30, 20, 10, 0][..])
        );

        // Failed import (wrong band count) must NOT alter or wipe existing profiles
        let bad_band_count = r#"[{"name": "Broken", "volumeAdjustments": [1.0, 2.0]}]"#;
        let err = handler
            .set(
                &mut state,
                &SettingId::ImportCustomEqualizerProfiles,
                bad_band_count.into(),
            )
            .await;
        assert!(err.is_err());
        assert!(get_profile(&store, "Broken").is_none());
        assert_eq!(
            get_profile(&store, "Bass Boost").as_deref(),
            Some(&[40, 30, 15, 0, 0, 5, 10, 15][..])
        );

        // Select both and export
        handler
            .set(
                &mut state,
                &SettingId::ExportCustomEqualizerProfiles,
                vec![Cow::from("Bass Boost"), Cow::from("Vocal")].into(),
            )
            .await
            .unwrap();
        let Setting::Information {
            translated_value: exported_json,
            ..
        } = handler
            .get(&state, &SettingId::ExportCustomEqualizerProfilesOutput)
            .unwrap()
        else {
            panic!("expected Information setting");
        };
        assert!(exported_json.contains("Bass Boost"));
        assert!(exported_json.contains("Vocal"));

        // Re-import exported JSON cleanly
        handler
            .set(
                &mut state,
                &SettingId::ImportCustomEqualizerProfiles,
                Cow::<'static, str>::Owned(exported_json).into(),
            )
            .await
            .unwrap();
        assert_eq!(
            get_profile(&store, "Bass Boost").as_deref(),
            Some(&[40, 30, 15, 0, 0, 5, 10, 15][..])
        );
    }
}
