use callback_infrastructure::automerge::transaction::Transactable;
use callback_infrastructure::automerge::{
    AutoCommit, AutomergeError, ObjId, ObjType, ROOT, ReadDoc, ScalarValue, Value,
};

use crate::note_icon::NoteIcon;

const TITLE: &str = "title";
const KIND: &str = "kind";
const ICON: &str = "icon";
const BODY: &str = "body";
const DELETED: &str = "deleted";
const LIST_KEY: &str = "list";
const TEXT_KEY: &str = "text";

#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum NoteKind {
    List,
    Text,
}

impl NoteKind {
    pub(crate) const fn storage_key(self) -> &'static str {
        match self {
            Self::List => LIST_KEY,
            Self::Text => TEXT_KEY,
        }
    }
}

pub(crate) struct Summary {
    pub(crate) title: Option<String>,
    pub(crate) kind: NoteKind,
    pub(crate) icon: NoteIcon,
    pub(crate) deleted: bool,
}

pub(crate) fn create(
    document: &mut AutoCommit,
    title: &str,
    kind: NoteKind,
    icon: NoteIcon,
) -> Result<(), AutomergeError> {
    document.put(ROOT, TITLE, title)?;
    document.put(ROOT, ICON, icon.storage_key())?;
    document.put(ROOT, KIND, kind.storage_key())?;
    if kind == NoteKind::Text {
        document.put_object(ROOT, BODY, ObjType::Text)?;
    }
    Ok(())
}

pub(crate) fn summary(document: &AutoCommit) -> Result<Summary, AutomergeError> {
    let kind: NoteKind = match root_string(document, KIND)?.as_deref() {
        Some(TEXT_KEY) => NoteKind::Text,
        _ => NoteKind::List,
    };
    let icon: Option<NoteIcon> = root_string(document, ICON)?
        .as_deref()
        .and_then(NoteIcon::from_storage_key);
    let title: Option<String> = root_string(document, TITLE)?;
    let deleted: bool = matches!(
        document.get(ROOT, DELETED)?,
        Some((Value::Scalar(value), _)) if value.as_ref() == &ScalarValue::Boolean(true)
    );
    Ok(Summary {
        title,
        kind,
        icon: icon.unwrap_or(NoteIcon::Cart),
        deleted,
    })
}

pub(crate) fn update(
    document: &mut AutoCommit,
    title: &str,
    icon: NoteIcon,
) -> Result<(), AutomergeError> {
    document.put(ROOT, TITLE, title)?;
    document.put(ROOT, ICON, icon.storage_key())
}

pub(crate) fn set_deleted(document: &mut AutoCommit, deleted: bool) -> Result<(), AutomergeError> {
    document.put(ROOT, DELETED, deleted)
}

pub(crate) fn body(document: &AutoCommit) -> Result<String, AutomergeError> {
    match body_object(document)? {
        Some(object) => document.text(&object),
        None => Ok(String::new()),
    }
}

pub(crate) fn set_body(document: &mut AutoCommit, text: &str) -> Result<bool, AutomergeError> {
    let Some(object) = body_object(document)? else {
        return Ok(false);
    };
    document.update_text(&object, text)?;
    Ok(true)
}

fn body_object(document: &AutoCommit) -> Result<Option<ObjId>, AutomergeError> {
    Ok(match document.get(ROOT, BODY)? {
        Some((Value::Object(ObjType::Text), object)) => Some(object),
        _ => None,
    })
}

fn root_string(document: &AutoCommit, field: &str) -> Result<Option<String>, AutomergeError> {
    Ok(match document.get(ROOT, field)? {
        Some((Value::Scalar(value), _)) => match value.as_ref() {
            ScalarValue::Str(text) => Some(text.to_string()),
            _ => None,
        },
        _ => None,
    })
}
