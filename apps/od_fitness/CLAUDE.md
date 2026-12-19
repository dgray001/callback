# od_fitness

Test app: exercises numeric keypad entry, per-day queries and a phone-only SQLite schema (`fitness.sqlite3`, separate from the device database).

- Schema: `entries(id, day, kind, description, calories)` indexed by `day`; `kind` is stored as `food` / `exercise` (`entry_kind.rs`).
- `day` is the ISO date (`YYYY-MM-DD`) supplied by Kotlin from the device clock; Rust never reads the clock.
- Calories arrive as text and are parsed in Rust; non-numeric, zero or blank-description entries are ignored.
- `DaySummary.net` = eaten - burned, signed.
- Kotlin holds the selected day; D-pad left/right changes it (never past today) unless a text field has focus. Clear on a focused entry calls `delete`.
- Not synced yet: partner accountability moves shared data into `Documents` (see `.claude/fitness.md`).
