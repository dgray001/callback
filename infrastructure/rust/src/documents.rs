use std::collections::HashMap;
use std::collections::hash_map::Entry;
use std::sync::{Arc, Mutex};

use automerge::sync::{Message, State, SyncDoc};
use automerge::{AutoCommit, AutomergeError};
use rusqlite::params;
use tokio::sync::Notify;

use crate::device::MIGRATIONS;
use crate::error::CallbackError;
use crate::journal;
use crate::locking::lock;
use crate::storage::Database;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Sharing {
    Partner,
    Private,
}

#[derive(Debug, Clone, Copy)]
pub struct DocumentKey<'a> {
    pub id: &'a str,
    pub sharing: Sharing,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StoredDocument {
    pub id: String,
    pub sharing: Sharing,
}

struct LoadedDocument {
    content: AutoCommit,
    sharing: Sharing,
}

#[derive(uniffi::Object)]
pub struct Documents {
    database: Arc<Database>,
    loaded: Mutex<HashMap<String, LoadedDocument>>,
    shared_changes: Notify,
}

impl Documents {
    pub(crate) fn new(database: Arc<Database>) -> Self {
        Self {
            database,
            loaded: Mutex::new(HashMap::new()),
            shared_changes: Notify::new(),
        }
    }

    pub fn in_memory() -> Result<Arc<Self>, CallbackError> {
        let database: Database = Database::open(":memory:", MIGRATIONS)?;
        Ok(Arc::new(Self::new(Arc::new(database))))
    }

    pub fn read<T>(
        &self,
        key: DocumentKey<'_>,
        view: impl FnOnce(&AutoCommit) -> Result<T, AutomergeError>,
    ) -> Result<T, CallbackError> {
        self.with_document(key, |document| Ok(view(&document.content)?))
    }

    pub fn change<T>(
        &self,
        key: DocumentKey<'_>,
        edit: impl FnOnce(&mut AutoCommit) -> Result<T, AutomergeError>,
    ) -> Result<T, CallbackError> {
        let (result, shared_change): (T, bool) = self.with_document(key, |document| {
            let heads_before = document.content.get_heads();
            let result: T = match edit(&mut document.content) {
                Ok(result) => result,
                Err(error) => {
                    document.content.rollback();
                    return Err(error.into());
                }
            };
            let changed: bool = document.content.get_heads() != heads_before;
            if changed {
                self.save(key.id, document, LOCAL_EDIT)?;
            }
            Ok((result, changed && document.sharing == Sharing::Partner))
        })?;
        if shared_change {
            self.shared_changes.notify_one();
        }
        Ok(result)
    }

    pub fn stored_with_prefix(&self, prefix: &str) -> Result<Vec<StoredDocument>, CallbackError> {
        self.database.query_rows(
            "SELECT id, shared FROM documents WHERE substr(id, 1, length(?1)) = ?1 ORDER BY id",
            [prefix],
            |row| {
                Ok(StoredDocument {
                    id: row.get(0)?,
                    sharing: sharing_for(row.get(1)?),
                })
            },
        )
    }

    pub fn remove(&self, id: &str) -> Result<(), CallbackError> {
        lock(&self.loaded).remove(id);
        self.database
            .execute("DELETE FROM documents WHERE id = ?1", [id])?;
        journal::record("d", &[&REMOVED, &id, &0]);
        Ok(())
    }

    pub(crate) async fn shared_change(&self) {
        self.shared_changes.notified().await;
    }

    pub(crate) fn shared_ids(&self) -> Result<Vec<String>, CallbackError> {
        self.database.query_rows(
            "SELECT id FROM documents WHERE shared ORDER BY id",
            [],
            |row| row.get(0),
        )
    }

    pub(crate) fn generate_sync_message(
        &self,
        id: &str,
        state: &mut State,
    ) -> Result<Option<Vec<u8>>, CallbackError> {
        self.with_document(DocumentKey::shared(id), |document| {
            if document.sharing != Sharing::Partner {
                return Ok(None);
            }
            let message: Option<Message> = document.content.sync()?.generate_sync_message(state);
            Ok(message.map(Message::encode))
        })
    }

    pub(crate) fn receive_sync_message(
        &self,
        id: &str,
        state: &mut State,
        encoded_message: &[u8],
    ) -> Result<bool, CallbackError> {
        let message: Message =
            Message::decode(encoded_message).map_err(|error| CallbackError::Document {
                reason: error.to_string(),
            })?;
        self.with_document(DocumentKey::shared(id), |document| {
            if document.sharing != Sharing::Partner {
                return Ok(false);
            }
            let heads_before = document.content.get_heads();
            document
                .content
                .sync()?
                .receive_sync_message(state, message)?;
            let changed: bool = document.content.get_heads() != heads_before;
            if changed {
                self.save(id, document, RECEIVED)?;
            }
            Ok(changed)
        })
    }

    fn with_document<T>(
        &self,
        key: DocumentKey<'_>,
        operation: impl FnOnce(&mut LoadedDocument) -> Result<T, CallbackError>,
    ) -> Result<T, CallbackError> {
        let mut loaded = lock(&self.loaded);
        let document: &mut LoadedDocument = match loaded.entry(key.id.to_owned()) {
            Entry::Occupied(entry) => entry.into_mut(),
            Entry::Vacant(entry) => entry.insert(self.load_or_create(key)?),
        };
        operation(document)
    }

    fn load_or_create(&self, key: DocumentKey<'_>) -> Result<LoadedDocument, CallbackError> {
        let stored: Option<(bool, Vec<u8>)> = self
            .database
            .query_rows(
                "SELECT shared, content FROM documents WHERE id = ?1",
                [key.id],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )?
            .into_iter()
            .next();
        let Some((shared, content)) = stored else {
            let mut document: LoadedDocument = LoadedDocument {
                content: AutoCommit::new(),
                sharing: key.sharing,
            };
            self.save(key.id, &mut document, CREATED)?;
            return Ok(document);
        };
        Ok(LoadedDocument {
            content: AutoCommit::load(&content)?,
            sharing: sharing_for(shared),
        })
    }

    fn save(
        &self,
        id: &str,
        document: &mut LoadedDocument,
        cause: &str,
    ) -> Result<(), CallbackError> {
        let content: Vec<u8> = document.content.save();
        self.database.execute(
            "INSERT INTO documents (id, shared, content) VALUES (?1, ?2, ?3)
             ON CONFLICT (id) DO UPDATE SET content = excluded.content",
            params![id, document.sharing == Sharing::Partner, content],
        )?;
        journal::record("d", &[&cause, &id, &content.len()]);
        Ok(())
    }
}

const CREATED: &str = "c";
const LOCAL_EDIT: &str = "l";
const RECEIVED: &str = "r";
const REMOVED: &str = "x";

const fn sharing_for(shared: bool) -> Sharing {
    if shared {
        Sharing::Partner
    } else {
        Sharing::Private
    }
}

impl<'a> DocumentKey<'a> {
    pub const fn shared(id: &'a str) -> Self {
        Self {
            id,
            sharing: Sharing::Partner,
        }
    }

    pub const fn private(id: &'a str) -> Self {
        Self {
            id,
            sharing: Sharing::Private,
        }
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use automerge::{ReadDoc, ScalarValue, Value, transaction::Transactable};

    use super::*;

    pub(crate) fn put_note(
        documents: &Documents,
        key: DocumentKey<'_>,
        text: &str,
    ) -> Result<(), CallbackError> {
        documents.change(key, |document| document.put(automerge::ROOT, "note", text))
    }

    pub(crate) fn note(
        documents: &Documents,
        key: DocumentKey<'_>,
    ) -> Result<Option<String>, CallbackError> {
        documents.read(key, |document| {
            Ok(match document.get(automerge::ROOT, "note")? {
                Some((Value::Scalar(scalar), _)) => match scalar.as_ref() {
                    ScalarValue::Str(text) => Some(text.to_string()),
                    _ => None,
                },
                _ => None,
            })
        })
    }

    #[test]
    fn removed_documents_are_gone_and_start_empty_when_reopened() -> Result<(), CallbackError> {
        let documents: Arc<Documents> = Documents::in_memory()?;
        put_note(&documents, DocumentKey::private("notes/a"), "milk")?;
        documents.remove("notes/a")?;
        assert_eq!(documents.stored_with_prefix("notes/")?, Vec::new());
        assert_eq!(note(&documents, DocumentKey::private("notes/a"))?, None);
        Ok(())
    }

    #[test]
    fn only_partner_documents_are_listed_for_sync() -> Result<(), CallbackError> {
        let documents: Arc<Documents> = Documents::in_memory()?;
        put_note(&documents, DocumentKey::shared("test/shared"), "hello")?;
        put_note(&documents, DocumentKey::private("test/private"), "secret")?;
        assert_eq!(documents.shared_ids()?, vec!["test/shared"]);
        assert_eq!(
            note(&documents, DocumentKey::private("test/private"))?.as_deref(),
            Some("secret")
        );
        Ok(())
    }

    #[test]
    fn stored_documents_are_listed_by_prefix() -> Result<(), CallbackError> {
        let documents: Arc<Documents> = Documents::in_memory()?;
        put_note(&documents, DocumentKey::private("app/b"), "b")?;
        put_note(&documents, DocumentKey::shared("app/a"), "a")?;
        put_note(&documents, DocumentKey::shared("other/c"), "c")?;
        let listed: Vec<StoredDocument> = documents.stored_with_prefix("app/")?;
        let expected: Vec<StoredDocument> = vec![
            StoredDocument {
                id: "app/a".to_owned(),
                sharing: Sharing::Partner,
            },
            StoredDocument {
                id: "app/b".to_owned(),
                sharing: Sharing::Private,
            },
        ];
        assert_eq!(listed, expected);
        Ok(())
    }

    #[test]
    fn stored_sharing_wins_over_the_requested_key() -> Result<(), CallbackError> {
        let documents: Arc<Documents> = Documents::in_memory()?;
        put_note(&documents, DocumentKey::private("test/doc"), "mine")?;
        let mut state: State = State::new();
        assert_eq!(
            documents.generate_sync_message("test/doc", &mut state)?,
            None
        );
        assert_eq!(documents.shared_ids()?, Vec::<String>::new());
        Ok(())
    }
}
