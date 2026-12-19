mod session;
mod wire;

use std::fmt::{Debug, Display, Formatter};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use iroh::endpoint::{Builder, Connection, VarInt};
use iroh::protocol::{AcceptError, ProtocolHandler, Router};
use iroh::{Endpoint, EndpointId};
use tokio::sync::{Notify, watch};

use crate::device::DeviceListener;
use crate::documents::Documents;
use crate::journal::{self, unix_millis};
use crate::locking::lock;
use crate::pairing::{PAIRING_ALPN, Pairing, PairingProtocol};

pub(crate) const DOCUMENTS_ALPN: &[u8] = b"callback/documents/1";
const SYNC_INTERVAL: Duration = Duration::from_secs(15);
const SYNC_TIMEOUT: Duration = Duration::from_secs(45);
const NOT_PAIRED_CODE: u32 = 1;
const BINDING: &str = "b";
const INITIATING: &str = "i";
const RESPONDING: &str = "r";

#[derive(Debug, Clone, Default, PartialEq, Eq, uniffi::Record)]
pub struct SyncStatus {
    pub online: bool,
    pub last_synced_unix_ms: Option<u64>,
    pub last_error: Option<String>,
}

#[derive(Debug)]
pub(crate) struct LinkError(String);

impl LinkError {
    pub(crate) fn new(reason: impl Into<String>) -> Self {
        Self(reason.into())
    }
}

impl Display for LinkError {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(&self.0)
    }
}

impl<E: std::error::Error> From<E> for LinkError {
    fn from(error: E) -> Self {
        Self(error.to_string())
    }
}

pub(crate) struct PartnerLink {
    documents: Arc<Documents>,
    listener: Arc<dyn DeviceListener>,
    partner: watch::Sender<Option<EndpointId>>,
    status: Mutex<SyncStatus>,
    sync_requested: Notify,
}

impl PartnerLink {
    pub(crate) fn new(
        documents: Arc<Documents>,
        listener: Arc<dyn DeviceListener>,
        partner: Option<EndpointId>,
    ) -> Self {
        Self {
            documents,
            listener,
            partner: watch::Sender::new(partner),
            status: Mutex::new(SyncStatus::default()),
            sync_requested: Notify::new(),
        }
    }

    pub(crate) fn partner(&self) -> Option<EndpointId> {
        *self.partner.borrow()
    }

    pub(crate) fn set_partner(&self, partner: Option<EndpointId>) {
        self.partner.send_replace(partner);
    }

    pub(crate) fn status(&self) -> SyncStatus {
        lock(&self.status).clone()
    }

    pub(crate) fn request_sync(&self) {
        self.sync_requested.notify_one();
    }

    pub(crate) async fn run(self: Arc<Self>, builder: Builder, pairing: Arc<Pairing>) {
        let router: Router = match builder.bind().await {
            Ok(endpoint) => Router::builder(endpoint)
                .accept(DOCUMENTS_ALPN, DocumentsProtocol(Arc::clone(&self)))
                .accept(PAIRING_ALPN, PairingProtocol(Arc::clone(&pairing)))
                .spawn(),
            Err(error) => return self.record(BINDING, Err(error.into())),
        };
        pairing.attach(router.endpoint().clone());
        lock(&self.status).online = true;
        journal::record("o", &[]);
        self.listener.status_changed();
        let mut partner_changes: watch::Receiver<Option<EndpointId>> = self.partner.subscribe();
        let mut connection: Option<Connection> = None;
        loop {
            if let Some(partner) = self.partner() {
                let outcome: Result<bool, LinkError> = tokio::time::timeout(
                    SYNC_TIMEOUT,
                    self.sync_with(router.endpoint(), partner, &mut connection),
                )
                .await
                .unwrap_or_else(|_| Err(LinkError::new("sync timed out")));
                if outcome.is_err() {
                    connection = None;
                }
                self.record(INITIATING, outcome);
            }
            tokio::select! {
                () = self.documents.shared_change() => {}
                () = self.sync_requested.notified() => {}
                () = tokio::time::sleep(SYNC_INTERVAL) => {}
                _ = partner_changes.changed() => connection = None,
            }
        }
    }

    async fn sync_with(
        &self,
        endpoint: &Endpoint,
        partner: EndpointId,
        cached: &mut Option<Connection>,
    ) -> Result<bool, LinkError> {
        let connection: Connection = match cached
            .take()
            .filter(|open: &Connection| open.close_reason().is_none())
        {
            Some(open) => open,
            None => endpoint.connect(partner, DOCUMENTS_ALPN).await?,
        };
        let (mut send, mut receive) = connection.open_bi().await?;
        let changed: bool = session::initiate(&self.documents, &mut send, &mut receive).await?;
        send.finish()?;
        *cached = Some(connection);
        Ok(changed)
    }

    async fn serve(&self, connection: Connection) {
        while self.partner() == Some(connection.remote_id()) {
            let Ok((mut send, mut receive)) = connection.accept_bi().await else {
                return;
            };
            if self.partner() != Some(connection.remote_id()) {
                break;
            }
            let outcome: Result<bool, LinkError> =
                session::respond(&self.documents, &mut send, &mut receive)
                    .await
                    .and_then(|changed: bool| Ok(send.finish().map(|()| changed)?));
            self.record(RESPONDING, outcome);
        }
        connection.close(VarInt::from_u32(NOT_PAIRED_CODE), b"not paired");
    }

    fn record(&self, role: &str, outcome: Result<bool, LinkError>) {
        let documents_changed: bool = {
            let mut status = lock(&self.status);
            match outcome {
                Ok(changed) => {
                    journal::record("s", &[&role, &u8::from(changed)]);
                    status.last_synced_unix_ms = Some(unix_millis());
                    status.last_error = None;
                    changed
                }
                Err(error) => {
                    let reason: String = error.to_string();
                    if status.last_error.as_ref() == Some(&reason) {
                        journal::record("E", &[&role]);
                    } else {
                        journal::record("e", &[&role, &reason]);
                    }
                    status.last_error = Some(reason);
                    false
                }
            }
        };
        if documents_changed {
            self.listener.documents_changed();
        }
        self.listener.status_changed();
    }
}

#[derive(Clone)]
struct DocumentsProtocol(Arc<PartnerLink>);

impl Debug for DocumentsProtocol {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> std::fmt::Result {
        formatter.write_str("DocumentsProtocol")
    }
}

impl ProtocolHandler for DocumentsProtocol {
    async fn accept(&self, connection: Connection) -> Result<(), AcceptError> {
        self.0.serve(connection).await;
        Ok(())
    }
}
