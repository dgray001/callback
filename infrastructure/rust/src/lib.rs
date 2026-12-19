uniffi::setup_scaffolding!();

mod device;
mod documents;
mod error;
pub mod journal;
mod locking;
mod pairing;
mod partner;
mod storage;

pub use automerge;
pub use rusqlite;

pub use device::{Device, DeviceListener};
pub use documents::{DocumentKey, Documents, Sharing, StoredDocument};
pub use error::CallbackError;
pub use journal::{AppEvent, open_journal, record_app_event};
pub use locking::lock;
pub use pairing::PairingStatus;
pub use partner::SyncStatus;
pub use storage::Database;
