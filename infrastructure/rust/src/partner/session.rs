use std::collections::HashMap;

use automerge::sync::State;
use tokio::io::{AsyncRead, AsyncWrite};

use super::LinkError;
use super::wire::{self, SyncEntry};
use crate::documents::Documents;

const MAX_ROUNDS: usize = 64;

pub(crate) async fn initiate(
    documents: &Documents,
    writer: &mut (impl AsyncWrite + Unpin),
    reader: &mut (impl AsyncRead + Unpin),
) -> Result<bool, LinkError> {
    let mut session: Session = Session::default();
    for _ in 0..MAX_ROUNDS {
        let outgoing: Vec<SyncEntry> = session.outgoing(documents)?;
        wire::write_batch(writer, &outgoing).await?;
        let incoming: Vec<SyncEntry> = wire::read_batch(reader)
            .await?
            .ok_or_else(|| LinkError::new("partner closed the sync stream early"))?;
        let quiet: bool = outgoing.is_empty() && incoming.is_empty();
        session.receive(documents, incoming)?;
        if quiet {
            return Ok(session.changed);
        }
    }
    Err(LinkError::new("sync did not settle"))
}

pub(crate) async fn respond(
    documents: &Documents,
    writer: &mut (impl AsyncWrite + Unpin),
    reader: &mut (impl AsyncRead + Unpin),
) -> Result<bool, LinkError> {
    let mut session: Session = Session::default();
    while let Some(incoming) = wire::read_batch(reader).await? {
        session.receive(documents, incoming)?;
        wire::write_batch(writer, &session.outgoing(documents)?).await?;
    }
    Ok(session.changed)
}

#[derive(Default)]
struct Session {
    states: HashMap<String, State>,
    changed: bool,
}

impl Session {
    fn outgoing(&mut self, documents: &Documents) -> Result<Vec<SyncEntry>, LinkError> {
        let mut entries: Vec<SyncEntry> = Vec::new();
        for document_id in documents.shared_ids()? {
            let state: &mut State = self.states.entry(document_id.clone()).or_default();
            if let Some(message) = documents.generate_sync_message(&document_id, state)? {
                entries.push(SyncEntry {
                    document_id,
                    message,
                });
            }
        }
        Ok(entries)
    }

    fn receive(&mut self, documents: &Documents, entries: Vec<SyncEntry>) -> Result<(), LinkError> {
        for entry in entries {
            let state: &mut State = self.states.entry(entry.document_id.clone()).or_default();
            self.changed |=
                documents.receive_sync_message(&entry.document_id, state, &entry.message)?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use tokio::io::AsyncWriteExt;

    use super::*;
    use crate::documents::DocumentKey;
    use crate::documents::tests::{note, put_note};

    async fn sync_pair(
        initiator: &Documents,
        responder: &Documents,
    ) -> Result<(bool, bool), LinkError> {
        let (initiator_io, responder_io) = tokio::io::duplex(64 * 1024);
        let (mut initiator_reader, mut initiator_writer) = tokio::io::split(initiator_io);
        let (mut responder_reader, mut responder_writer) = tokio::io::split(responder_io);
        let initiating = async {
            let changed: bool =
                initiate(initiator, &mut initiator_writer, &mut initiator_reader).await?;
            initiator_writer.shutdown().await?;
            Ok::<bool, LinkError>(changed)
        };
        let responding = respond(responder, &mut responder_writer, &mut responder_reader);
        let (initiator_changed, responder_changed) = tokio::join!(initiating, responding);
        Ok((initiator_changed?, responder_changed?))
    }

    #[tokio::test]
    async fn shared_documents_flow_both_ways_and_private_ones_stay_home() -> Result<(), LinkError> {
        let alice: Arc<Documents> = Documents::in_memory()?;
        let bob: Arc<Documents> = Documents::in_memory()?;
        put_note(&alice, DocumentKey::shared("test/from-alice"), "hi bob")?;
        put_note(&alice, DocumentKey::private("test/diary"), "private")?;
        put_note(&bob, DocumentKey::shared("test/from-bob"), "hi alice")?;

        assert_eq!(sync_pair(&alice, &bob).await?, (true, true));

        assert_eq!(
            note(&bob, DocumentKey::shared("test/from-alice"))?.as_deref(),
            Some("hi bob")
        );
        assert_eq!(
            note(&alice, DocumentKey::shared("test/from-bob"))?.as_deref(),
            Some("hi alice")
        );
        assert!(!bob.shared_ids()?.contains(&"test/diary".to_owned()));
        assert_eq!(sync_pair(&bob, &alice).await?, (false, false));
        Ok(())
    }

    #[tokio::test]
    async fn concurrent_edits_converge_on_both_sides() -> Result<(), LinkError> {
        let alice: Arc<Documents> = Documents::in_memory()?;
        let bob: Arc<Documents> = Documents::in_memory()?;
        let key: DocumentKey<'_> = DocumentKey::shared("test/list");
        put_note(&alice, key, "first")?;
        sync_pair(&alice, &bob).await?;
        put_note(&alice, key, "alice edit")?;
        put_note(&bob, key, "bob edit")?;

        sync_pair(&bob, &alice).await?;

        let alice_view: Option<String> = note(&alice, key)?;
        assert_eq!(alice_view, note(&bob, key)?);
        assert!(alice_view.is_some_and(|text: String| text.ends_with("edit")));
        Ok(())
    }
}
