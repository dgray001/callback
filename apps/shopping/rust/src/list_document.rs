use callback_infrastructure::automerge::transaction::Transactable;
use callback_infrastructure::automerge::{
    ActorId, AutoCommit, AutomergeError, ObjId, ObjType, ROOT, ReadDoc, ScalarValue, Value,
};

use crate::ShoppingItem;

const NAME: &str = "name";
const CHECKED: &str = "checked";
const QUANTITY: &str = "quantity";
const TITLE: &str = "title";

struct StoredItem {
    item: ShoppingItem,
    object: ObjId,
}

pub(crate) fn items(document: &AutoCommit) -> Result<Vec<ShoppingItem>, AutomergeError> {
    let mut stored: Vec<StoredItem> = Vec::new();
    for id in document.keys(ROOT) {
        let Some(object) = item_object(document, &id)? else {
            continue;
        };
        let name: String = match scalar(document, &object, NAME)? {
            Some(ScalarValue::Str(name)) => name.to_string(),
            _ => continue,
        };
        let checked: bool = matches!(
            scalar(document, &object, CHECKED)?,
            Some(ScalarValue::Boolean(true))
        );
        let quantity: u32 = quantity(document, &object)?
            .and_then(|count: i64| u32::try_from(count).ok())
            .unwrap_or(1)
            .max(1);
        stored.push(StoredItem {
            item: ShoppingItem {
                id,
                name,
                quantity,
                checked,
            },
            object,
        });
    }
    stored.sort_by(|left: &StoredItem, right: &StoredItem| {
        (left.item.checked, &left.object).cmp(&(right.item.checked, &right.object))
    });
    Ok(stored
        .into_iter()
        .map(|stored: StoredItem| stored.item)
        .collect())
}

pub(crate) fn add(document: &mut AutoCommit, name: &str) -> Result<(), AutomergeError> {
    let object: ObjId =
        document.put_object(ROOT, ActorId::random().to_hex_string(), ObjType::Map)?;
    document.put(&object, NAME, name)?;
    document.put(&object, QUANTITY, ScalarValue::counter(1))?;
    document.put(&object, CHECKED, false)
}

pub(crate) fn remove(document: &mut AutoCommit, id: &str) -> Result<(), AutomergeError> {
    if item_object(document, id)?.is_some() {
        document.delete(ROOT, id)?;
    }
    Ok(())
}

pub(crate) fn change_quantity(
    document: &mut AutoCommit,
    id: &str,
    delta: i64,
) -> Result<(), AutomergeError> {
    let Some(object) = item_object(document, id)? else {
        return Ok(());
    };
    let Some(current) = quantity(document, &object)? else {
        return document.put(&object, QUANTITY, ScalarValue::counter((1 + delta).max(1)));
    };
    if current + delta >= 1 {
        document.increment(&object, QUANTITY, delta)?;
    }
    Ok(())
}

pub(crate) fn toggle(document: &mut AutoCommit, id: &str) -> Result<(), AutomergeError> {
    let Some(object) = item_object(document, id)? else {
        return Ok(());
    };
    let checked: bool = matches!(
        scalar(document, &object, CHECKED)?,
        Some(ScalarValue::Boolean(true))
    );
    document.put(&object, CHECKED, !checked)
}

pub(crate) fn remove_checked(document: &mut AutoCommit) -> Result<(), AutomergeError> {
    let checked_ids: Vec<String> = items(document)?
        .into_iter()
        .filter(|item: &ShoppingItem| item.checked)
        .map(|item: ShoppingItem| item.id)
        .collect();
    for id in checked_ids {
        document.delete(ROOT, id)?;
    }
    Ok(())
}

pub(crate) fn title(document: &AutoCommit) -> Result<Option<String>, AutomergeError> {
    Ok(match scalar(document, &ROOT, TITLE)? {
        Some(ScalarValue::Str(title)) => Some(title.to_string()),
        _ => None,
    })
}

pub(crate) fn set_title(document: &mut AutoCommit, title: &str) -> Result<(), AutomergeError> {
    document.put(ROOT, TITLE, title)
}

fn quantity(document: &AutoCommit, object: &ObjId) -> Result<Option<i64>, AutomergeError> {
    Ok(scalar(document, object, QUANTITY)?.and_then(|value: ScalarValue| value.as_i64()))
}

fn item_object(document: &AutoCommit, id: &str) -> Result<Option<ObjId>, AutomergeError> {
    Ok(match document.get(ROOT, id)? {
        Some((Value::Object(ObjType::Map), object)) => Some(object),
        _ => None,
    })
}

fn scalar(
    document: &AutoCommit,
    object: &ObjId,
    field: &str,
) -> Result<Option<ScalarValue>, AutomergeError> {
    Ok(match document.get(object, field)? {
        Some((Value::Scalar(value), _)) => Some(value.into_owned()),
        _ => None,
    })
}
