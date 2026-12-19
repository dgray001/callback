uniffi::setup_scaffolding!();

mod device;
mod documents;
mod error;
mod locking;
mod partner;
mod storage;

pub use automerge;
pub use rusqlite;

pub use device::{Device, DeviceListener};
pub use documents::{DocumentKey, Documents, Sharing, StoredDocument};
pub use error::CallbackError;
pub use locking::lock;
pub use partner::SyncStatus;
pub use storage::Database;
