uniffi::setup_scaffolding!();

mod list_document;

use std::sync::Arc;

use callback_infrastructure::automerge::ActorId;
use callback_infrastructure::{CallbackError, DocumentKey, Documents, Sharing, StoredDocument};

const LIST_PREFIX: &str = "shopping/";

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct ShoppingList {
    pub id: String,
    pub name: String,
    pub shared: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct ShoppingItem {
    pub id: String,
    pub name: String,
    pub quantity: u32,
    pub checked: bool,
}

#[derive(uniffi::Object)]
pub struct ShoppingLists {
    documents: Arc<Documents>,
}

#[uniffi::export]
impl ShoppingLists {
    #[uniffi::constructor]
    pub fn new(documents: Arc<Documents>) -> Self {
        Self { documents }
    }

    pub fn lists(&self) -> Result<Vec<ShoppingList>, CallbackError> {
        let mut lists: Vec<ShoppingList> = Vec::new();
        for stored in self.documents.stored_with_prefix(LIST_PREFIX)? {
            let title: Option<String> = self
                .documents
                .read(existing(&stored.id), list_document::title)?;
            lists.push(list_record(stored, title));
        }
        lists.sort_by_cached_key(|list: &ShoppingList| (list.name.to_lowercase(), list.id.clone()));
        Ok(lists)
    }

    pub fn create_list(&self, name: &str, shared: bool) -> Result<Option<String>, CallbackError> {
        let name: &str = name.trim();
        if name.is_empty() {
            return Ok(None);
        }
        let id: String = format!("{LIST_PREFIX}{}", ActorId::random().to_hex_string());
        let sharing: Sharing = if shared {
            Sharing::Partner
        } else {
            Sharing::Private
        };
        let key: DocumentKey<'_> = DocumentKey { id: &id, sharing };
        self.documents
            .change(key, |document| list_document::set_title(document, name))?;
        Ok(Some(id))
    }

    pub fn items(&self, list_id: &str) -> Result<Vec<ShoppingItem>, CallbackError> {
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

fn list_record(stored: StoredDocument, title: Option<String>) -> ShoppingList {
    let fallback: &str = stored.id.strip_prefix(LIST_PREFIX).unwrap_or(&stored.id);
    ShoppingList {
        name: title.unwrap_or_else(|| fallback.to_owned()),
        shared: stored.sharing == Sharing::Partner,
        id: stored.id,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn names(lists: &ShoppingLists, list_id: &str) -> Result<Vec<String>, CallbackError> {
        Ok(lists
            .items(list_id)?
            .into_iter()
            .map(|item: ShoppingItem| item.name)
            .collect())
    }

    fn new_list(lists: &ShoppingLists, name: &str, shared: bool) -> Result<String, CallbackError> {
        lists
            .create_list(name, shared)?
            .ok_or(CallbackError::Document {
                reason: "list not created".to_owned(),
            })
    }

    #[test]
    fn lists_are_created_with_sharing_and_sorted_by_name() -> Result<(), CallbackError> {
        let lists: ShoppingLists = ShoppingLists::new(Documents::in_memory()?);
        assert_eq!(lists.create_list("  ", true)?, None);
        let costco: String = new_list(&lists, "costco", false)?;
        let groceries: String = new_list(&lists, " Groceries ", true)?;
        let listed: Vec<(String, String, bool)> = lists
            .lists()?
            .into_iter()
            .map(|list: ShoppingList| (list.id, list.name, list.shared))
            .collect();
        let expected: Vec<(String, String, bool)> = vec![
            (costco, "costco".to_owned(), false),
            (groceries, "Groceries".to_owned(), true),
        ];
        assert_eq!(listed, expected);
        Ok(())
    }

    #[test]
    fn blank_names_are_rejected_and_names_are_trimmed() -> Result<(), CallbackError> {
        let lists: ShoppingLists = ShoppingLists::new(Documents::in_memory()?);
        let list: String = new_list(&lists, "groceries", true)?;
        assert!(!lists.add(&list, "   ")?);
        assert!(lists.add(&list, "  milk ")?);
        assert_eq!(names(&lists, &list)?, vec!["milk"]);
        Ok(())
    }

    #[test]
    fn quantity_never_drops_below_one_and_items_remove_singly() -> Result<(), CallbackError> {
        let lists: ShoppingLists = ShoppingLists::new(Documents::in_memory()?);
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
        let lists: ShoppingLists = ShoppingLists::new(Documents::in_memory()?);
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
