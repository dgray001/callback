use callback_infrastructure::rusqlite::types::{FromSql, FromSqlError, FromSqlResult, ValueRef};

#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum EntryKind {
    Food,
    Exercise,
}

impl EntryKind {
    const FOOD_KEY: &'static str = "food";
    const EXERCISE_KEY: &'static str = "exercise";

    pub fn storage_key(self) -> &'static str {
        match self {
            Self::Food => Self::FOOD_KEY,
            Self::Exercise => Self::EXERCISE_KEY,
        }
    }
}

impl FromSql for EntryKind {
    fn column_result(value: ValueRef<'_>) -> FromSqlResult<Self> {
        match value.as_str()? {
            Self::FOOD_KEY => Ok(Self::Food),
            Self::EXERCISE_KEY => Ok(Self::Exercise),
            _ => Err(FromSqlError::InvalidType),
        }
    }
}
