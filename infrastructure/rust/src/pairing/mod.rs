mod beacon;
mod handshake;

use std::collections::HashSet;
use std::fmt::{Debug, Formatter};
use std::net::SocketAddr;
use std::sync::{Arc, Mutex, OnceLock};
use std::time::Duration;

use iroh::endpoint::{Connection, VarInt};
use iroh::protocol::{AcceptError, ProtocolHandler};
use iroh::{Endpoint, EndpointId};
use tokio::runtime::Handle;
use tokio::task::JoinHandle;

use crate::device::DeviceListener;
use crate::journal;
use crate::locking::lock;
use crate::partner::LinkError;
pub(crate) use beacon::BEACON_PORT;
use beacon::Beacon;

pub(crate) const PAIRING_ALPN: &[u8] = b"callback/pairing/1";
const SEARCH_TIMEOUT: Duration = Duration::from_secs(180);
const HANDSHAKE_TIMEOUT: Duration = Duration::from_secs(30);
const CLOSE_GRACE: Duration = Duration::from_secs(5);
const NOT_PAIRING_CODE: u32 = 2;

#[derive(Debug, Clone, Default, PartialEq, Eq, uniffi::Enum)]
pub enum PairingStatus {
    #[default]
    Idle,
    Searching,
    Confirming {
        partner_id: String,
        code: String,
    },
    Failed {
        reason: String,
    },
}

#[derive(Default)]
struct PairingState {
    status: PairingStatus,
    search: Option<JoinHandle<()>>,
}

pub(crate) struct Pairing {
    own: EndpointId,
    beacon_port: u16,
    listener: Arc<dyn DeviceListener>,
    endpoint: OnceLock<Endpoint>,
    state: Mutex<PairingState>,
}

impl Pairing {
    pub(crate) fn new(
        own: EndpointId,
        beacon_port: u16,
        listener: Arc<dyn DeviceListener>,
    ) -> Self {
        Self {
            own,
            beacon_port,
            listener,
            endpoint: OnceLock::new(),
            state: Mutex::new(PairingState::default()),
        }
    }

    pub(crate) fn attach(&self, endpoint: Endpoint) {
        let _: Result<(), Endpoint> = self.endpoint.set(endpoint);
    }

    pub(crate) fn status(&self) -> PairingStatus {
        lock(&self.state).status.clone()
    }

    pub(crate) fn start(self: &Arc<Self>, runtime: &Handle, extra_targets: Vec<String>) {
        let targets: Vec<SocketAddr> = extra_targets
            .into_iter()
            .filter_map(|target: String| target.trim().parse().ok())
            .collect();
        {
            let mut state = lock(&self.state);
            if let Some(previous) = state.search.take() {
                previous.abort();
            }
            state.status = PairingStatus::Searching;
            state.search = Some(runtime.spawn(Arc::clone(self).search(targets)));
        }
        journal::record("qs", &[]);
        self.listener.status_changed();
    }

    pub(crate) fn reset(&self) {
        if let Some(search) = std::mem::take(&mut *lock(&self.state)).search {
            search.abort();
        }
        self.listener.status_changed();
    }

    fn settle(&self, outcome: PairingStatus) {
        {
            let mut state = lock(&self.state);
            if state.status != PairingStatus::Searching {
                return;
            }
            if let Some(search) = state.search.take() {
                search.abort();
            }
            state.status = outcome;
        }
        self.listener.status_changed();
    }

    async fn search(self: Arc<Self>, targets: Vec<SocketAddr>) {
        let outcome: Result<(), LinkError> =
            tokio::time::timeout(SEARCH_TIMEOUT, self.search_until_paired(&targets))
                .await
                .unwrap_or_else(|_| Err(LinkError::new("no phone found on this Wi-Fi")));
        if let Err(error) = outcome {
            journal::record("qe", &[&error]);
            let reason: String = error.to_string();
            self.settle(PairingStatus::Failed { reason });
        }
    }

    async fn search_until_paired(&self, targets: &[SocketAddr]) -> Result<(), LinkError> {
        let endpoint: Endpoint = self
            .endpoint
            .get()
            .cloned()
            .ok_or_else(|| LinkError::new("network not started yet"))?;
        let mut beacon: Beacon = Beacon::bind(&self.own, self.beacon_port, targets).await?;
        let mut heard: HashSet<EndpointId> = HashSet::new();
        loop {
            let peer: EndpointId = beacon.next_peer().await?;
            if heard.insert(peer) {
                journal::record("qf", &[&peer]);
            }
            if self.own < peer {
                match self.initiate(&endpoint, peer).await {
                    Ok(code) => {
                        self.confirm_with(peer, code);
                        return Ok(());
                    }
                    Err(error) => journal::record("qe", &[&error]),
                }
            }
        }
    }

    async fn initiate(&self, endpoint: &Endpoint, peer: EndpointId) -> Result<String, LinkError> {
        let attempt = async {
            let connection: Connection = endpoint.connect(peer, PAIRING_ALPN).await?;
            let (mut send, mut receive) = connection.open_bi().await?;
            let code: String = handshake::initiate(
                &mut send,
                &mut receive,
                self.own.as_bytes(),
                peer.as_bytes(),
            )
            .await?;
            connection.close(VarInt::from_u32(0), b"paired");
            Ok::<String, LinkError>(code)
        };
        tokio::time::timeout(HANDSHAKE_TIMEOUT, attempt)
            .await
            .unwrap_or_else(|_| Err(LinkError::new("pairing timed out")))
    }

    async fn respond(&self, connection: Connection) {
        let peer: EndpointId = connection.remote_id();
        if self.status() != PairingStatus::Searching {
            connection.close(VarInt::from_u32(NOT_PAIRING_CODE), b"not pairing");
            return;
        }
        let attempt = async {
            let (mut send, mut receive) = connection.accept_bi().await?;
            handshake::respond(
                &mut send,
                &mut receive,
                self.own.as_bytes(),
                peer.as_bytes(),
            )
            .await
        };
        match tokio::time::timeout(HANDSHAKE_TIMEOUT, attempt).await {
            Ok(Ok(code)) => self.confirm_with(peer, code),
            Ok(Err(error)) => journal::record("qe", &[&error]),
            Err(_) => journal::record("qe", &[&"pairing timed out"]),
        }
        let _: Result<_, _> = tokio::time::timeout(CLOSE_GRACE, connection.closed()).await;
    }

    fn confirm_with(&self, peer: EndpointId, code: String) {
        journal::record("qc", &[&peer]);
        let partner_id: String = peer.to_string();
        self.settle(PairingStatus::Confirming { partner_id, code });
    }
}

#[derive(Clone)]
pub(crate) struct PairingProtocol(pub(crate) Arc<Pairing>);

impl Debug for PairingProtocol {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> std::fmt::Result {
        formatter.write_str("PairingProtocol")
    }
}

impl ProtocolHandler for PairingProtocol {
    async fn accept(&self, connection: Connection) -> Result<(), AcceptError> {
        self.0.respond(connection).await;
        Ok(())
    }
}
