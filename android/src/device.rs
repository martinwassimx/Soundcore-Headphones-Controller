use std::sync::{Arc, Mutex};

use openscq30_lib::device::OpenSCQ30Device as LibOpenSCQ30Device;
use tokio::task::JoinHandle;

use crate::serializable;

#[derive(uniffi::Object)]
pub struct OpenSCQ30Device {
    pub inner: Arc<dyn LibOpenSCQ30Device + Send + Sync>,
    connection_status_callback: Arc<Mutex<Option<Arc<dyn ConnectionStatusCallback>>>>,
    connection_status_handle: JoinHandle<()>,
    watch_for_changes_callback: Arc<Mutex<Option<Arc<dyn NotificationCallback>>>>,
    watch_for_changes_handle: JoinHandle<()>,
}

impl Drop for OpenSCQ30Device {
    fn drop(&mut self) {
        self.connection_status_handle.abort();
        self.watch_for_changes_handle.abort();
    }
}

impl OpenSCQ30Device {
    pub async fn new(inner: Arc<dyn LibOpenSCQ30Device + Send + Sync>) -> Self {
        let connection_status_callback: Arc<Mutex<Option<Arc<dyn ConnectionStatusCallback>>>> =
            Default::default();
        let connection_status_handle = {
            let connection_status_callback = connection_status_callback.clone();
            let inner = inner.clone();
            tokio::spawn(async move {
                loop {
                    if inner.connection_status().changed().await.is_err() {
                        break;
                    }
                    let callback = {
                        connection_status_callback
                            .lock()
                            .unwrap_or_else(|poisoned| {
                                tracing::error!(
                                    "connection_status_callback mutex poisoned; recovering"
                                );
                                poisoned.into_inner()
                            })
                            .clone()
                    };
                    if let Some(callback) = callback {
                        callback.on_change(serializable::ConnectionStatus(
                            inner.connection_status().borrow().to_owned(),
                        ));
                    }
                }
            })
        };
        let watch_for_changes_callback: Arc<Mutex<Option<Arc<dyn NotificationCallback>>>> =
            Default::default();
        let watch_for_changes_handle = {
            let watch_for_changes_callback = watch_for_changes_callback.clone();
            let inner = inner.clone();
            tokio::spawn(async move {
                let mut watcher = inner.watch_for_changes();
                loop {
                    if watcher.changed().await.is_err() {
                        break;
                    }
                    let callback = {
                        watch_for_changes_callback
                            .lock()
                            .unwrap_or_else(|poisoned| {
                                tracing::error!(
                                    "watch_for_changes_callback mutex poisoned; recovering"
                                );
                                poisoned.into_inner()
                            })
                            .clone()
                    };
                    if let Some(callback) = callback {
                        callback.on_notify();
                    }
                }
            })
        };
        Self {
            inner,
            connection_status_callback,
            connection_status_handle,
            watch_for_changes_callback,
            watch_for_changes_handle,
        }
    }
}

#[uniffi::export(async_runtime = "tokio")]
impl OpenSCQ30Device {
    pub fn set_connection_status_callback(&self, callback: Arc<dyn ConnectionStatusCallback>) {
        let mut guard = self
            .connection_status_callback
            .lock()
            .unwrap_or_else(|poisoned| {
                tracing::error!("connection_status_callback mutex poisoned on set; recovering");
                poisoned.into_inner()
            });
        *guard = Some(callback);
        self.connection_status_callback.clear_poison();
    }

    fn set_watch_for_changes_callback(&self, callback: Arc<dyn NotificationCallback>) {
        let mut guard = self
            .watch_for_changes_callback
            .lock()
            .unwrap_or_else(|poisoned| {
                tracing::error!("watch_for_changes_callback mutex poisoned on set; recovering");
                poisoned.into_inner()
            });
        *guard = Some(callback);
        self.watch_for_changes_callback.clear_poison();
    }

    pub fn model(&self) -> serializable::DeviceModel {
        serializable::DeviceModel(self.inner.model())
    }

    pub fn categories(&self) -> Vec<serializable::CategoryId> {
        self.inner
            .categories()
            .into_iter()
            .map(serializable::CategoryId)
            .collect()
    }

    pub fn settings_in_category(
        &self,
        category_id: serializable::CategoryId,
    ) -> Vec<serializable::SettingId> {
        self.inner
            .settings_in_category(&category_id.0)
            .into_iter()
            .map(serializable::SettingId)
            .collect()
    }

    pub fn setting(&self, setting_id: serializable::SettingId) -> Option<serializable::Setting> {
        self.inner.setting(&setting_id.0).map(serializable::Setting)
    }

    pub async fn set_setting_values(
        &self,
        setting_values: Vec<SettingIdValuePair>,
    ) -> Result<(), crate::OpenSCQ30Error> {
        self.inner
            .set_setting_values(
                setting_values
                    .into_iter()
                    .map(|pair| (pair.setting.0, pair.value.0))
                    .collect(),
            )
            .await
            .map_err(Into::into)
    }
}

#[derive(uniffi::Record)]
pub struct SettingIdValuePair {
    setting: serializable::SettingId,
    value: serializable::Value,
}

#[uniffi::export(with_foreign)]
pub trait ConnectionStatusCallback: Send + Sync {
    fn on_change(&self, connection_status: serializable::ConnectionStatus);
}

#[uniffi::export(with_foreign)]
pub trait NotificationCallback: Send + Sync {
    fn on_notify(&self);
}

#[cfg(test)]
mod tests {
    use super::*;
    use async_trait::async_trait;
    use openscq30_lib::{
        DeviceModel,
        connection::ConnectionStatus,
        device,
        settings::{CategoryId, Setting, SettingId, Value},
    };
    use tokio::sync::watch;

    struct DummyDevice {
        status_tx: watch::Sender<ConnectionStatus>,
        changes_tx: watch::Sender<()>,
    }

    #[async_trait]
    impl LibOpenSCQ30Device for DummyDevice {
        fn connection_status(&self) -> watch::Receiver<ConnectionStatus> {
            self.status_tx.subscribe()
        }
        fn model(&self) -> DeviceModel {
            DeviceModel::SoundcoreA3028
        }
        fn categories(&self) -> Vec<CategoryId> {
            Vec::new()
        }
        fn settings_in_category(&self, _category_id: &CategoryId) -> Vec<SettingId> {
            Vec::new()
        }
        fn setting(&self, _setting_id: &SettingId) -> Option<Setting> {
            None
        }
        fn watch_for_changes(&self) -> watch::Receiver<()> {
            self.changes_tx.subscribe()
        }
        async fn set_setting_values(&self, _values: Vec<(SettingId, Value)>) -> device::Result<()> {
            Ok(())
        }
    }

    #[tokio::test]
    async fn callback_does_not_hold_mutex_guard_and_recovers_from_poison() {
        let (status_tx, _) = watch::channel(ConnectionStatus::Connected);
        let (changes_tx, _) = watch::channel(());
        let inner = Arc::new(DummyDevice {
            status_tx: status_tx.clone(),
            changes_tx: changes_tx.clone(),
        });
        let device = Arc::new(OpenSCQ30Device::new(inner).await);

        // Poison connection_status_callback intentionally
        let mutex_clone = device.connection_status_callback.clone();
        let _ = std::thread::spawn(move || {
            let _g = mutex_clone.lock().unwrap();
            panic!("intentional poison");
        })
        .join();
        assert!(device.connection_status_callback.is_poisoned());

        struct ReentrantCallback {
            device: Arc<OpenSCQ30Device>,
            called: Arc<std::sync::atomic::AtomicBool>,
            notify: Arc<tokio::sync::Notify>,
        }
        impl ConnectionStatusCallback for ReentrantCallback {
            fn on_change(&self, _status: serializable::ConnectionStatus) {
                // Must not deadlock: mutex guard was dropped before invoking on_change
                drop(self.device.connection_status_callback.try_lock().unwrap());
                self.called.store(true, std::sync::atomic::Ordering::SeqCst);
                self.notify.notify_one();
            }
        }

        let called = Arc::new(std::sync::atomic::AtomicBool::new(false));
        let notify = Arc::new(tokio::sync::Notify::new());
        device.set_connection_status_callback(Arc::new(ReentrantCallback {
            device: device.clone(),
            called: called.clone(),
            notify: notify.clone(),
        }));
        assert!(!device.connection_status_callback.is_poisoned());

        tokio::task::yield_now().await;
        status_tx.send_replace(ConnectionStatus::Disconnected);
        tokio::time::timeout(std::time::Duration::from_secs(1), notify.notified())
            .await
            .expect("callback timed out");
        assert!(called.load(std::sync::atomic::Ordering::SeqCst));
    }
}
