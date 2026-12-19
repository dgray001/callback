use std::sync::Arc;

use iroh::endpoint::{Builder, presets};
use iroh::{Endpoint, EndpointId, SecretKey};
use tokio::runtime::Runtime;

use crate::documents::Documents;
use crate::error::CallbackError;
use crate::journal;
use crate::pairing::{BEACON_PORT, Pairing, PairingStatus};
use crate::partner::{PartnerLink, SyncStatus};
use crate::storage::Database;

pub(crate) const MIGRATIONS: &[&str] = &["
    CREATE TABLE documents (id TEXT PRIMARY KEY, shared INTEGER NOT NULL, content BLOB NOT NULL);
    CREATE TABLE settings (key TEXT PRIMARY KEY, value TEXT NOT NULL);
"];
const PARTNER_SETTING: &str = "partner";
const RUNTIME_THREADS: usize = 2;

#[uniffi::export(with_foreign)]
pub trait DeviceListener: Send + Sync {
    fn documents_changed(&self);
    fn status_changed(&self);
}

#[derive(uniffi::Object)]
pub struct Device {
    endpoint_id: EndpointId,
    database: Arc<Database>,
    documents: Arc<Documents>,
    link: Arc<PartnerLink>,
    pairing: Arc<Pairing>,
    runtime: Runtime,
}

#[uniffi::export]
impl Device {
    #[uniffi::constructor]
    pub fn open(
        database_path: &str,
        secret_key: Vec<u8>,
        listener: Arc<dyn DeviceListener>,
    ) -> Result<Self, CallbackError> {
        let secret_key: SecretKey = SecretKey::from_bytes(
            &<[u8; 32]>::try_from(secret_key).map_err(|_| CallbackError::InvalidSecretKey)?,
        );
        let builder: Builder = Endpoint::builder(presets::N0).secret_key(secret_key.clone());
        Self::open_with(database_path, &secret_key, builder, BEACON_PORT, listener)
    }

    pub fn endpoint_id(&self) -> String {
        self.endpoint_id.to_string()
    }

    pub fn partner_id(&self) -> Option<String> {
        self.link
            .partner()
            .map(|partner: EndpointId| partner.to_string())
    }

    pub fn pair(&self, partner_id: &str) -> Result<bool, CallbackError> {
        let hex: String = partner_id
            .chars()
            .filter(char::is_ascii_alphanumeric)
            .map(|character: char| character.to_ascii_lowercase())
            .collect();
        let Ok(partner) = hex.parse::<EndpointId>() else {
            return Ok(false);
        };
        if partner == self.endpoint_id {
            return Ok(false);
        }
        self.database.execute(
            "INSERT INTO settings (key, value) VALUES (?1, ?2)
             ON CONFLICT (key) DO UPDATE SET value = excluded.value",
            [PARTNER_SETTING, partner.to_string().as_str()],
        )?;
        self.link.set_partner(Some(partner));
        journal::record("p", &[&partner]);
        Ok(true)
    }

    pub fn unpair(&self) -> Result<(), CallbackError> {
        self.database
            .execute("DELETE FROM settings WHERE key = ?1", [PARTNER_SETTING])?;
        self.link.set_partner(None);
        journal::record("u", &[]);
        Ok(())
    }

    pub fn status(&self) -> SyncStatus {
        self.link.status()
    }

    pub fn sync_now(&self) {
        self.link.request_sync();
    }

    pub fn documents(&self) -> Arc<Documents> {
        Arc::clone(&self.documents)
    }

    pub fn start_pairing(&self, extra_beacon_targets: Vec<String>) {
        self.pairing
            .start(self.runtime.handle(), extra_beacon_targets);
    }

    pub fn pairing_status(&self) -> PairingStatus {
        self.pairing.status()
    }

    pub fn confirm_pairing(&self) -> Result<bool, CallbackError> {
        let PairingStatus::Confirming { partner_id, .. } = self.pairing.status() else {
            return Ok(false);
        };
        let paired: bool = self.pair(&partner_id)?;
        self.pairing.reset();
        Ok(paired)
    }

    pub fn cancel_pairing(&self) {
        journal::record("qn", &[]);
        self.pairing.reset();
    }
}

impl Device {
    pub(crate) fn open_with(
        database_path: &str,
        secret_key: &SecretKey,
        builder: Builder,
        beacon_port: u16,
        listener: Arc<dyn DeviceListener>,
    ) -> Result<Self, CallbackError> {
        let endpoint_id: EndpointId = secret_key.public();
        let database: Arc<Database> = Arc::new(Database::open(database_path, MIGRATIONS)?);
        let documents: Arc<Documents> = Arc::new(Documents::new(Arc::clone(&database)));
        let stored_partner: Option<EndpointId> = database
            .query_rows(
                "SELECT value FROM settings WHERE key = ?1",
                [PARTNER_SETTING],
                |row| row.get::<_, String>(0),
            )?
            .first()
            .and_then(|value: &String| value.parse().ok());
        let pairing: Arc<Pairing> = Arc::new(Pairing::new(
            endpoint_id,
            beacon_port,
            Arc::clone(&listener),
        ));
        let link: Arc<PartnerLink> = Arc::new(PartnerLink::new(
            Arc::clone(&documents),
            listener,
            stored_partner,
        ));
        let runtime: Runtime = tokio::runtime::Builder::new_multi_thread()
            .worker_threads(RUNTIME_THREADS)
            .enable_all()
            .build()?;
        runtime.spawn(Arc::clone(&link).run(builder, Arc::clone(&pairing)));
        Ok(Self {
            endpoint_id,
            database,
            documents,
            link,
            pairing,
            runtime,
        })
    }
}

#[cfg(test)]
mod tests {
    use std::net::{SocketAddr, UdpSocket};
    use std::time::{Duration, Instant};

    use iroh::address_lookup::MemoryLookup;
    use iroh::{EndpointAddr, RelayMode};

    use super::*;
    use crate::documents::DocumentKey;
    use crate::documents::tests::{note, put_note};

    struct IgnoredEvents;

    impl DeviceListener for IgnoredEvents {
        fn documents_changed(&self) {}
        fn status_changed(&self) {}
    }

    fn local_device(lookup: &MemoryLookup) -> Result<(Device, u16), Box<dyn std::error::Error>> {
        let secret_key: SecretKey = SecretKey::generate();
        let address: SocketAddr = UdpSocket::bind("127.0.0.1:0")?.local_addr()?;
        lookup.add_endpoint_info(EndpointAddr::new(secret_key.public()).with_ip_addr(address));
        let builder: Builder = Endpoint::builder(presets::Minimal)
            .relay_mode(RelayMode::Disabled)
            .address_lookup(lookup.clone())
            .secret_key(secret_key.clone())
            .bind_addr(address)?;
        let beacon_port: u16 = UdpSocket::bind("127.0.0.1:0")?.local_addr()?.port();
        let device: Device = Device::open_with(
            ":memory:",
            &secret_key,
            builder,
            beacon_port,
            Arc::new(IgnoredEvents),
        )?;
        Ok((device, beacon_port))
    }

    #[test]
    fn paired_devices_sync_shared_documents_over_iroh() -> Result<(), Box<dyn std::error::Error>> {
        let lookup: MemoryLookup = MemoryLookup::new();
        let (alice, _): (Device, u16) = local_device(&lookup)?;
        let (bob, _): (Device, u16) = local_device(&lookup)?;
        assert!(!alice.pair("not an id")?);
        assert!(alice.pair(&bob.endpoint_id())?);
        assert!(bob.pair(&alice.endpoint_id())?);
        let key: DocumentKey<'_> = DocumentKey::shared("test/list");
        put_note(&alice.documents(), key, "milk")?;

        let deadline: Instant = Instant::now() + Duration::from_secs(30);
        while note(&bob.documents(), key)?.as_deref() != Some("milk") {
            assert!(
                Instant::now() < deadline,
                "bob never received the note: {:?}",
                bob.status()
            );
            std::thread::sleep(Duration::from_millis(100));
        }
        assert_eq!(alice.status().last_error, None);
        Ok(())
    }

    #[test]
    fn nearby_pairing_shows_one_code_on_both_phones_and_confirms()
    -> Result<(), Box<dyn std::error::Error>> {
        let lookup: MemoryLookup = MemoryLookup::new();
        let (alice, alice_port): (Device, u16) = local_device(&lookup)?;
        let (bob, bob_port): (Device, u16) = local_device(&lookup)?;
        let deadline: Instant = Instant::now() + Duration::from_secs(30);
        while !(alice.status().online && bob.status().online) {
            assert!(Instant::now() < deadline, "endpoints never came online");
            std::thread::sleep(Duration::from_millis(50));
        }
        alice.start_pairing(vec![format!("127.0.0.1:{bob_port}")]);
        bob.start_pairing(vec![format!("127.0.0.1:{alice_port}")]);
        let confirming =
            |device: &Device| matches!(device.pairing_status(), PairingStatus::Confirming { .. });
        while !(confirming(&alice) && confirming(&bob)) {
            assert!(
                Instant::now() < deadline,
                "pairing stalled: {:?} {:?}",
                alice.pairing_status(),
                bob.pairing_status()
            );
            std::thread::sleep(Duration::from_millis(50));
        }
        let code = |device: &Device| match device.pairing_status() {
            PairingStatus::Confirming { code, .. } => code,
            _ => String::new(),
        };
        assert_eq!(code(&alice), code(&bob));
        assert!(alice.confirm_pairing()? && bob.confirm_pairing()?);
        assert_eq!(alice.partner_id(), Some(bob.endpoint_id()));
        assert_eq!(bob.partner_id(), Some(alice.endpoint_id()));
        assert_eq!(alice.pairing_status(), PairingStatus::Idle);
        Ok(())
    }
}
