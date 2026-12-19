use std::collections::HashSet;

use callback_infrastructure::automerge::transaction::Transactable;
use callback_infrastructure::automerge::{AutoCommit, ROOT, ReadDoc};
use callback_infrastructure::{CallbackError, DocumentKey, Documents};

const PURGED_ID: &str = "notes-local/purged";

pub(crate) fn ids(documents: &Documents) -> Result<HashSet<String>, CallbackError> {
    documents.read(DocumentKey::private(PURGED_ID), |document: &AutoCommit| {
        Ok(document.keys(ROOT).collect())
    })
}

pub(crate) fn add(documents: &Documents, note_id: &str) -> Result<(), CallbackError> {
    documents.change(
        DocumentKey::private(PURGED_ID),
        |document: &mut AutoCommit| document.put(ROOT, note_id, true),
    )
}
