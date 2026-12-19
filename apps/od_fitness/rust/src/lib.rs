uniffi::setup_scaffolding!();

mod entry_kind;

use callback_infrastructure::rusqlite::params;
use callback_infrastructure::{CallbackError, Database, journal};

pub use entry_kind::EntryKind;

const MIGRATIONS: &[&str] = &["CREATE TABLE entries (
    id INTEGER PRIMARY KEY,
    day TEXT NOT NULL,
    kind TEXT NOT NULL,
    description TEXT NOT NULL,
    calories INTEGER NOT NULL CHECK (calories > 0)
);
CREATE INDEX entries_by_day ON entries (day);"];

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct FitnessEntry {
    pub id: i64,
    pub kind: EntryKind,
    pub description: String,
    pub calories: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct DaySummary {
    pub entries: Vec<FitnessEntry>,
    pub eaten: u32,
    pub burned: u32,
    pub net: i64,
}

#[derive(uniffi::Object)]
pub struct FitnessLog {
    database: Database,
}

#[uniffi::export]
impl FitnessLog {
    #[uniffi::constructor]
    pub fn new(database_path: &str) -> Result<Self, CallbackError> {
        Ok(Self {
            database: Database::open(database_path, MIGRATIONS)?,
        })
    }

    pub fn log(
        &self,
        day: &str,
        kind: EntryKind,
        description: &str,
        calories: &str,
    ) -> Result<bool, CallbackError> {
        let description: &str = description.trim();
        let Some(calories) = calories
            .trim()
            .parse::<u32>()
            .ok()
            .filter(|&value| value > 0)
        else {
            return Ok(false);
        };
        if description.is_empty() {
            return Ok(false);
        }
        self.database.execute(
            "INSERT INTO entries (day, kind, description, calories) VALUES (?1, ?2, ?3, ?4)",
            params![day, kind.storage_key(), description, calories],
        )?;
        journal::record("fa", &[&day, &kind.storage_key(), &calories]);
        Ok(true)
    }

    pub fn delete(&self, id: i64) -> Result<bool, CallbackError> {
        let deleted: bool = self
            .database
            .execute("DELETE FROM entries WHERE id = ?1", [id])?
            > 0;
        journal::record("fd", &[&id, &u8::from(deleted)]);
        Ok(deleted)
    }

    pub fn day_summary(&self, day: &str) -> Result<DaySummary, CallbackError> {
        let entries: Vec<FitnessEntry> = self.database.query_rows(
            "SELECT id, kind, description, calories FROM entries WHERE day = ?1 ORDER BY id",
            [day],
            |row| {
                Ok(FitnessEntry {
                    id: row.get(0)?,
                    kind: row.get(1)?,
                    description: row.get(2)?,
                    calories: row.get(3)?,
                })
            },
        )?;
        let total_for = |kind: EntryKind| -> u32 {
            entries
                .iter()
                .filter(|entry| entry.kind == kind)
                .map(|entry| entry.calories)
                .sum()
        };
        let eaten: u32 = total_for(EntryKind::Food);
        let burned: u32 = total_for(EntryKind::Exercise);
        Ok(DaySummary {
            entries,
            eaten,
            burned,
            net: i64::from(eaten) - i64::from(burned),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const DAY: &str = "2026-12-18";

    #[test]
    fn invalid_entries_are_rejected() -> Result<(), CallbackError> {
        let log: FitnessLog = FitnessLog::new(":memory:")?;
        assert!(!log.log(DAY, EntryKind::Food, "toast", "abc")?);
        assert!(!log.log(DAY, EntryKind::Food, "toast", "0")?);
        assert!(!log.log(DAY, EntryKind::Food, "  ", "120")?);
        assert_eq!(log.day_summary(DAY)?.entries, Vec::new());
        Ok(())
    }

    #[test]
    fn deleted_entries_leave_the_summary() -> Result<(), CallbackError> {
        let log: FitnessLog = FitnessLog::new(":memory:")?;
        assert!(log.log(DAY, EntryKind::Food, "toast", "120")?);
        let id: i64 = log.day_summary(DAY)?.entries[0].id;
        assert!(log.delete(id)?);
        assert!(!log.delete(id)?);
        assert_eq!(log.day_summary(DAY)?.eaten, 0);
        Ok(())
    }

    #[test]
    fn summary_totals_only_the_requested_day() -> Result<(), CallbackError> {
        let log: FitnessLog = FitnessLog::new(":memory:")?;
        assert!(log.log(DAY, EntryKind::Food, "oatmeal", " 300 ")?);
        assert!(log.log(DAY, EntryKind::Exercise, "run", "450")?);
        assert!(log.log("2026-12-17", EntryKind::Food, "pizza", "900")?);
        let summary: DaySummary = log.day_summary(DAY)?;
        assert_eq!(
            (summary.eaten, summary.burned, summary.net),
            (300, 450, -150)
        );
        assert_eq!(summary.entries.len(), 2);
        Ok(())
    }
}
