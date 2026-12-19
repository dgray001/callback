# shopping

Test app: exercises T9 text entry, keypad list navigation, and partner sync of per-list documents.

- Each list is its own document `shopping/<random hex>`, shared or private as a whole (chosen at creation), with a root `title` scalar. `lists()` discovers them via `Documents::stored_with_prefix`, so lists the partner creates appear automatically. Legacy `shopping/shared` / `shopping/private` show their id suffix as the name.
- Operations on an existing list open it as `DocumentKey::private`, so an unknown id can never create a document that syncs.
- `list_document.rs`: each item is a map `{name, quantity, checked}` under a random hex key at the root, so concurrent adds never collide. `quantity` is an Automerge counter, so increments on both phones add up; it never drops below 1.
- Order: unchecked first, then by Automerge object ID (Lamport counter), which is creation order and identical on both phones without reading the clock.
- Names are trimmed in Rust; blank names are ignored. Keys on a focused item: OK toggles, `#`/`*` change quantity, Clear (DEL or CLEAR) removes.
- No list deletion yet.
