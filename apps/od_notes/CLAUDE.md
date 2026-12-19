# od_notes

Notes shared with the partner or kept private: checklists (`NoteKind::List`) or free text (`NoteKind::Text`).

- Each note is its own document `notes/<random hex>`, shared or private as a whole (chosen at creation). `note_document.rs` owns the root fields `title`, `kind`, `icon` and, for text notes, the Automerge Text `body`, written with `update_text` so concurrent edits merge. `notes()` discovers documents via `Documents::stored_with_prefix`, so notes the partner creates appear automatically.
- `note_icon.rs`: 20 icons stored by key; unknown keys fall back to cart. PNGs are 16x16 (badges 8x8) in `res/drawable-nodpi`, drawn at whole-number scale without filtering.
- Screens: `NotesActivity` card grid (columns = screen width / 96dp, 3 on the Callback) plus New note; `NewNoteActivity` picks name, kind, sharing and icon; `ListActivity` and `TextNoteActivity` open one note by `NOTE_ID_EXTRA`. Every screen below the grid has a `<` header button (`headerWithBack`) that finishes back to it. Text notes save on every edit.
- Operations on an existing note open it as `DocumentKey::private`, so an unknown id can never create a document that syncs.
- `list_document.rs`: each item is a map `{name, quantity, checked}` under a random hex key at the root, so concurrent adds never collide. `quantity` is an Automerge counter, so increments on both phones add up; it never drops below 1.
- Order: unchecked first, then by Automerge object ID (Lamport counter), which is creation order and identical on both phones without reading the clock.
- Names are trimmed in Rust; blank names are ignored. Keys on a focused item: OK toggles, `#`/`*` change quantity, Clear (DEL or CLEAR) removes.
- No deletion or renaming yet.
