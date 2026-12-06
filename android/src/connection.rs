use std::{collections::HashSet, panic::Location, sync::Arc};

use async_trait::async_trait;
use macaddr::MacAddr6;
use openscq30_lib::{
    ConnectionBackends,
    connection::{
        self, ConnectionStatus, RfcommBackend, RfcommConnection, RfcommServiceSelectionStrategy,
    },
};
use thiserror::Error;
use tokio::sync::{mpsc, watch};
use uuid::Uuid;

use crate::{AndroidError, serializable};

#[derive(uniffi::Object)]
pub struct ManualConnectionBackends {
    rfcomm: Arc<dyn AndroidRfcommConnectionBackend>,
}

#[uniffi::export]
impl ManualConnectionBackends {
    #[uniffi::constructor]
    pub fn new(rfcomm: Arc<dyn AndroidRfcommConnectionBackend>) -> Self {
        Self { rfcomm }
    }
}

impl ConnectionBackends for ManualConnectionBackends {
    type Rfcomm = ManualRfcommConnectionBackend;

    async fn rfcomm(&self) -> connection::Result<Self::Rfcomm> {
        Ok(ManualRfcommConnectionBackend {
            inner: self.rfcomm.to_owned(),
        })
    }
}

#[uniffi::export(with_foreign)]
#[async_trait]
pub trait AndroidRfcommConnectionBackend: Send + Sync {
    async fn devices(&self) -> Result<Vec<serializable::ConnectionDescriptor>, AndroidError>;
    // We can't directly return a rust struct from a foreign implementation, so an output parameter is used instead
    async fn connect(
        &self,
        mac_address: serializable::MacAddr6,
        service_selection_strategy: AndroidRfcommServiceSelectionStrategy,
        output_box: Arc<ManualRfcommConnectionBox>,
    ) -> Result<(), AndroidError>;
}

#[derive(uniffi::Enum)]
#[uniffi(name = "RfcommServiceSelectionStrategy")]
pub enum AndroidRfcommServiceSelectionStrategy {
    Constant { uuid: serializable::Uuid },
    Dynamic { select_service: Arc<UuidSelector> },
}

impl From<RfcommServiceSelectionStrategy> for AndroidRfcommServiceSelectionStrategy {
    fn from(value: RfcommServiceSelectionStrategy) -> Self {
        match value {
            RfcommServiceSelectionStrategy::Constant(uuid) => Self::Constant {
                uuid: serializable::Uuid(uuid),
            },
            RfcommServiceSelectionStrategy::Dynamic(select_uuid) => Self::Dynamic {
                select_service: Arc::new(UuidSelector(select_uuid)),
            },
        }
    }
}

#[derive(uniffi::Object)]
pub struct UuidSelector(fn(HashSet<Uuid>) -> Uuid);

#[uniffi::export]
impl UuidSelector {
    pub fn select(&self, uuids: Vec<serializable::Uuid>) -> serializable::Uuid {
        serializable::Uuid((self.0)(uuids.into_iter().map(|uuid| uuid.0).collect()))
    }
}

#[derive(Default, uniffi::Object)]
/// Having a uniffi foreign trait return another uniffi foreign trait doesn't seem to work,
/// so having an output parameter rather than returning the value directly is used as a workaround.
pub struct ManualRfcommConnectionBox {
    inner: std::sync::Mutex<Option<Arc<ManualRfcommConnection>>>,
}

#[uniffi::export]
impl ManualRfcommConnectionBox {
    pub fn set(&self, inner: Option<Arc<ManualRfcommConnection>>) {
        match self.inner.lock() {
            Ok(mut guard) => *guard = inner,
            Err(mut poisoned) => {
                tracing::error!("ManualRfcommConnectionBox mutex poisoned on set; resetting");
                **poisoned.get_mut() = inner;
                self.inner.clear_poison();
            }
        }
    }

    pub fn get(&self) -> Option<Arc<ManualRfcommConnection>> {
        match self.inner.lock() {
            Ok(mut guard) => guard.take(),
            Err(_) => {
                tracing::error!("ManualRfcommConnectionBox mutex poisoned on get; returning None");
                None
            }
        }
    }
}

impl ManualRfcommConnectionBox {
    #[track_caller]
    pub(crate) fn take_checked(&self) -> connection::Result<Option<Arc<ManualRfcommConnection>>> {
        self.inner
            .lock()
            .map(|mut guard| guard.take())
            .map_err(|_| connection::Error::Other {
                source: "ManualRfcommConnectionBox mutex poisoned".into(),
                location: Location::caller(),
            })
    }
}

pub struct ManualRfcommConnectionBackend {
    inner: Arc<dyn AndroidRfcommConnectionBackend>,
}

#[async_trait]
impl RfcommBackend for ManualRfcommConnectionBackend {
    async fn devices(&self) -> connection::Result<HashSet<connection::ConnectionDescriptor>> {
        let descriptors = self
            .inner
            .devices()
            .await
            .map_err(|err| connection::Error::Other {
                source: Box::new(err),
                location: Location::caller(),
            })?;
        Ok(descriptors
            .into_iter()
            .map(|descriptor| descriptor.0)
            .collect())
    }

    async fn connect(
        &self,
        mac_address: MacAddr6,
        service_selection_strategy: RfcommServiceSelectionStrategy,
    ) -> connection::Result<Arc<dyn RfcommConnection + Send + Sync>> {
        let output_box = Arc::new(ManualRfcommConnectionBox::default());
        self.inner
            .connect(
                serializable::MacAddr6(mac_address),
                service_selection_strategy.into(),
                output_box.clone(),
            )
            .await
            .map_err(|err| connection::Error::Other {
                source: Box::new(err),
                location: Location::caller(),
            })?;
        Ok(Arc::new(WrappedManualRfcommConnection(
            output_box
                .take_checked()?
                .ok_or_else(|| connection::Error::DeviceNotFound {
                    source: None,
                    location: Location::caller(),
                })?,
        )))
    }
}

#[uniffi::export(with_foreign)]
#[async_trait]
pub trait AndroidRfcommConnectionWriter: Send + Sync {
    async fn write(&self, data: Vec<u8>);
    fn close_socket(&self);
}

#[derive(Error, Debug, uniffi::Error)]
pub enum ConnectionError {
    #[error("the device connection write queue is full")]
    WriteQueueFullError,
    #[error("internal lock poisoned")]
    LockPoisoned,
}
pub struct WrappedManualRfcommConnection(Arc<ManualRfcommConnection>);

// The inner Arc will still have outstanding references in Kotlin until the socket is closed, so the socket
// must be closed in this wrapper's Drop rather than the inner value's Drop to avoid leaking the resource.
impl Drop for WrappedManualRfcommConnection {
    fn drop(&mut self) {
        self.0.connection_writer.close_socket();
    }
}

#[async_trait]
impl RfcommConnection for WrappedManualRfcommConnection {
    fn connection_status(&self) -> watch::Receiver<ConnectionStatus> {
        self.0.connection_status_sender.subscribe()
    }

    async fn write(&self, data: &[u8]) -> connection::Result<()> {
        self.0.connection_writer.write(data.to_owned()).await;
        Ok(())
    }

    fn read_channel(&self) -> mpsc::Receiver<Vec<u8>> {
        let (sender, receiver) = mpsc::channel(50);
        match self.0.inbound_packets_sender.write() {
            Ok(mut guard) => *guard = Some(sender),
            Err(mut poisoned) => {
                tracing::error!(
                    "inbound_packets_sender RwLock poisoned on read_channel; resetting"
                );
                **poisoned.get_mut() = Some(sender);
                self.0.inbound_packets_sender.clear_poison();
            }
        }

        receiver
    }
}

// Locks are from std::sync, so make sure to not hold across await points
#[derive(uniffi::Object)]
pub struct ManualRfcommConnection {
    connection_status_sender: watch::Sender<ConnectionStatus>,
    connection_writer: Arc<dyn AndroidRfcommConnectionWriter>,
    inbound_packets_sender: std::sync::RwLock<Option<mpsc::Sender<Vec<u8>>>>,
}

#[uniffi::export]
impl ManualRfcommConnection {
    #[uniffi::constructor]
    pub fn new(connection_writer: Arc<dyn AndroidRfcommConnectionWriter>) -> Self {
        let (connection_status_sender, _) = watch::channel(ConnectionStatus::Connected);
        Self {
            connection_status_sender,
            connection_writer,
            inbound_packets_sender: std::sync::RwLock::new(None),
        }
    }
}

#[uniffi::export]
impl ManualRfcommConnection {
    pub fn add_inbound_packet(&self, inbound_packet: Vec<u8>) -> Result<(), ConnectionError> {
        tracing::info!("got packet {inbound_packet:?}");
        let maybe_sender = match self.inbound_packets_sender.read() {
            Ok(guard) => guard.clone(),
            Err(_) => {
                tracing::error!(
                    "ManualConnection: inbound_packets_sender RwLock poisoned on add_inbound_packet"
                );
                return Err(ConnectionError::LockPoisoned);
            }
        };
        match maybe_sender {
            Some(sender) => sender
                .blocking_send(inbound_packet)
                .map_err(|_| ConnectionError::WriteQueueFullError),
            None => {
                tracing::warn!(
                    "ManualConnection: add_inbound_packet called while inbound_packet_sender is None with {inbound_packet:?}"
                );
                Ok(())
            }
        }
    }

    pub fn set_connection_status(&self, connection_status: serializable::ConnectionStatus) {
        self.connection_status_sender
            .send_replace(connection_status.0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct DummyWriter;
    #[async_trait]
    impl AndroidRfcommConnectionWriter for DummyWriter {
        async fn write(&self, _data: Vec<u8>) {}
        fn close_socket(&self) {}
    }

    #[test]
    fn poisoned_connection_box_returns_none_instead_of_panicking() {
        let conn_box = Arc::new(ManualRfcommConnectionBox::default());
        let conn = Arc::new(ManualRfcommConnection::new(Arc::new(DummyWriter)));
        conn_box.set(Some(conn));

        let box_clone = conn_box.clone();
        let _ = std::thread::spawn(move || {
            let _g = box_clone.inner.lock().unwrap();
            panic!("intentional poison");
        })
        .join();

        assert!(conn_box.inner.is_poisoned());
        assert!(matches!(
            conn_box.take_checked(),
            Err(connection::Error::Other { .. })
        ));
        assert!(conn_box.get().is_none());
    }

    #[test]
    fn inbound_packet_does_not_hold_rwlock_and_errors_when_poisoned() {
        let conn = Arc::new(ManualRfcommConnection::new(Arc::new(DummyWriter)));
        let wrapped = WrappedManualRfcommConnection(conn.clone());
        let mut rx = wrapped.read_channel();

        // Guard must not be held during send
        conn.add_inbound_packet(vec![1, 2, 3]).unwrap();
        assert_eq!(rx.try_recv().unwrap(), vec![1, 2, 3]);
        drop(conn.inbound_packets_sender.try_write().unwrap());

        // Poison RwLock
        let conn_clone = conn.clone();
        let _ = std::thread::spawn(move || {
            let _g = conn_clone.inbound_packets_sender.write().unwrap();
            panic!("intentional poison");
        })
        .join();

        assert!(matches!(
            conn.add_inbound_packet(vec![4, 5]),
            Err(ConnectionError::LockPoisoned)
        ));
    }
}
