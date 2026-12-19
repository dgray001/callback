uniffi::setup_scaffolding!();

mod list_document;
mod note_document;
mod note_icon;

use std::sync::Arc;

use callback_infrastructure::automerge::ActorId;
use callback_infrastructure::{
    CallbackError, DocumentKey, Documents, Sharing, StoredDocument, journal,
};
pub use note_document::NoteKind;
use note_document::Summary;
pub use note_icon::NoteIcon;

const NOTE_PREFIX: &str = "notes/";

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct Note {
    pub id: String,
    pub name: String,
    pub shared: bool,
    pub kind: NoteKind,
    pub icon: NoteIcon,
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct NoteItem {
    pub id: String,
    pub name: String,
    pub quantity: u32,
    pub checked: bool,
}

#[derive(uniffi::Object)]
pub struct Notes {
    documents: Arc<Documents>,
}

#[uniffi::export]
impl Notes {
    #[uniffi::constructor]
    pub fn new(documents: Arc<Documents>) -> Self {
        Self { documents }
    }

    pub fn notes(&self) -> Result<Vec<Note>, CallbackError> {
        let mut notes: Vec<Note> = Vec::new();
        for stored in self.documents.stored_with_prefix(NOTE_PREFIX)? {
            let summary: Summary = self
                .documents
                .read(existing(&stored.id), note_document::summary)?;
            notes.push(note_record(stored, summary));
        }
        notes.sort_by_cached_key(|note: &Note| (note.name.to_lowercase(), note.id.clone()));
        Ok(notes)
    }

    pub fn note(&self, note_id: &str) -> Result<Option<Note>, CallbackError> {
        Ok(self
            .notes()?
            .into_iter()
            .find(|note: &Note| note.id == note_id))
    }

    pub fn create(
        &self,
        name: &str,
        kind: NoteKind,
        icon: NoteIcon,
        shared: bool,
    ) -> Result<Option<String>, CallbackError> {
        let name: &str = name.trim();
        if name.is_empty() {
            return Ok(None);
        }
        let id: String = format!("{NOTE_PREFIX}{}", ActorId::random().to_hex_string());
        let sharing: Sharing = if shared {
            Sharing::Partner
        } else {
            Sharing::Private
        };
        let key: DocumentKey<'_> = DocumentKey { id: &id, sharing };
        self.documents.change(key, |document| {
            note_document::create(document, name, kind, icon)
        })?;
        journal::record(
            "nc",
            &[
                &id,
                &kind.storage_key(),
                &icon.storage_key(),
                &u8::from(shared),
            ],
        );
        Ok(Some(id))
    }

    pub fn body(&self, note_id: &str) -> Result<String, CallbackError> {
        self.documents.read(existing(note_id), note_document::body)
    }

    pub fn set_body(&self, note_id: &str, text: &str) -> Result<bool, CallbackError> {
        self.documents.change(existing(note_id), |document| {
            note_document::set_body(document, text)
        })
    }

    pub fn items(&self, list_id: &str) -> Result<Vec<NoteItem>, CallbackError> {
        self.documents.read(existing(list_id), list_document::items)
    }

    pub fn add(&self, list_id: &str, name: &str) -> Result<bool, CallbackError> {
        let name: &str = name.trim();
        if name.is_empty() {
            return Ok(false);
        }
        self.documents.change(existing(list_id), |document| {
            list_document::add(document, name)
        })?;
        Ok(true)
    }

    pub fn toggle(&self, list_id: &str, item_id: &str) -> Result<(), CallbackError> {
        self.documents.change(existing(list_id), |document| {
            list_document::toggle(document, item_id)
        })
    }

    pub fn change_quantity(
        &self,
        list_id: &str,
        item_id: &str,
        delta: i64,
    ) -> Result<(), CallbackError> {
        self.documents.change(existing(list_id), |document| {
            list_document::change_quantity(document, item_id, delta)
        })
    }

    pub fn remove(&self, list_id: &str, item_id: &str) -> Result<(), CallbackError> {
        self.documents.change(existing(list_id), |document| {
            list_document::remove(document, item_id)
        })
    }

    pub fn remove_checked(&self, list_id: &str) -> Result<(), CallbackError> {
        self.documents
            .change(existing(list_id), list_document::remove_checked)
    }
}

const fn existing(list_id: &str) -> DocumentKey<'_> {
    DocumentKey::private(list_id)
}

fn note_record(stored: StoredDocument, summary: Summary) -> Note {
    let fallback: &str = stored.id.strip_prefix(NOTE_PREFIX).unwrap_or(&stored.id);
    Note {
        name: summary.title.unwrap_or_else(|| fallback.to_owned()),
        shared: stored.sharing == Sharing::Partner,
        kind: summary.kind,
        icon: summary.icon,
        id: stored.id,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn names(lists: &Notes, list_id: &str) -> Result<Vec<String>, CallbackError> {
        Ok(lists
            .items(list_id)?
            .into_iter()
            .map(|item: NoteItem| item.name)
            .collect())
    }

    fn new_list(lists: &Notes, name: &str, shared: bool) -> Result<String, CallbackError> {
        lists
            .create(name, NoteKind::List, NoteIcon::Cart, shared)?
            .ok_or(CallbackError::Document {
                reason: "list not created".to_owned(),
            })
    }

    #[test]
    fn lists_are_created_with_sharing_and_sorted_by_name() -> Result<(), CallbackError> {
        let lists: Notes = Notes::new(Documents::in_memory()?);
        assert_eq!(
            lists.create("  ", NoteKind::List, NoteIcon::Cart, true)?,
            None
        );
        let costco: String = new_list(&lists, "costco", false)?;
        let groceries: String = new_list(&lists, " Groceries ", true)?;
        let listed: Vec<(String, String, bool)> = lists
            .notes()?
            .into_iter()
            .map(|list: Note| (list.id, list.name, list.shared))
            .collect();
        let expected: Vec<(String, String, bool)> = vec![
            (costco, "costco".to_owned(), false),
            (groceries, "Groceries".to_owned(), true),
        ];
        assert_eq!(listed, expected);
        Ok(())
    }

    #[test]
    fn text_notes_keep_icon_kind_and_body() -> Result<(), CallbackError> {
        let notes: Notes = Notes::new(Documents::in_memory()?);
        let id: Option<String> = notes.create("Ideas", NoteKind::Text, NoteIcon::Pencil, false)?;
        let id: String = id.unwrap_or_default();
        assert!(notes.set_body(&id, "first line\nsecond")?);
        assert_eq!(notes.body(&id)?, "first line\nsecond");
        let note: Option<Note> = notes.note(&id)?;
        let summary: Option<(NoteKind, NoteIcon, bool)> =
            note.map(|note: Note| (note.kind, note.icon, note.shared));
        assert_eq!(summary, Some((NoteKind::Text, NoteIcon::Pencil, false)));
        Ok(())
    }

    #[test]
    fn blank_names_are_rejected_and_names_are_trimmed() -> Result<(), CallbackError> {
        let lists: Notes = Notes::new(Documents::in_memory()?);
        let list: String = new_list(&lists, "groceries", true)?;
        assert!(!lists.add(&list, "   ")?);
        assert!(lists.add(&list, "  milk ")?);
        assert_eq!(names(&lists, &list)?, vec!["milk"]);
        Ok(())
    }

    #[test]
    fn quantity_never_drops_below_one_and_items_remove_singly() -> Result<(), CallbackError> {
        let lists: Notes = Notes::new(Documents::in_memory()?);
        let list: String = new_list(&lists, "groceries", true)?;
        lists.add(&list, "eggs")?;
        lists.add(&list, "milk")?;
        let eggs: String = lists.items(&list)?[0].id.clone();
        lists.change_quantity(&list, &eggs, 2)?;
        lists.change_quantity(&list, &eggs, -5)?;
        assert_eq!(lists.items(&list)?[0].quantity, 3);
        lists.remove(&list, &eggs)?;
        assert_eq!(names(&lists, &list)?, vec!["milk"]);
        Ok(())
    }

    #[test]
    fn checked_items_sort_last_and_are_removed_together() -> Result<(), CallbackError> {
        let lists: Notes = Notes::new(Documents::in_memory()?);
        let list: String = new_list(&lists, "private", false)?;
        lists.add(&list, "eggs")?;
        lists.add(&list, "bread")?;
        let eggs_id: String = lists.items(&list)?[0].id.clone();
        lists.toggle(&list, &eggs_id)?;
        assert_eq!(names(&lists, &list)?, vec!["bread", "eggs"]);
        lists.remove_checked(&list)?;
        assert_eq!(names(&lists, &list)?, vec!["bread"]);
        Ok(())
    }
}
