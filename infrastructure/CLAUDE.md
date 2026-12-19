# infrastructure

## rust/ (`callback-infrastructure`)
- Linked into `hub/rust`'s single `cdylib`; Kotlin bindings land in package `uniffi.callback_infrastructure`.
- Re-exports `rusqlite` and `automerge` so apps use the pinned versions without declaring them.
- `CallbackError` is the one FFI error enum (Kotlin `CallbackException`); fields avoid the name `message` (clashes with `Throwable.message`).
- `Database::open(path, migrations)`: append-only migrations, index + 1 stored in `PRAGMA user_version`. Never edit or reorder a shipped migration.
- `lock` ignores mutex poisoning; every FFI object holding mutable state uses it.

### Device (`device.rs`)
- One per process, opened by Kotlin `CallbackApplication`. Owns `callback.sqlite3` (`documents`, `settings`), the `Documents` store, a 2-thread tokio runtime and the `PartnerLink`.
- Identity: the iroh secret key arrives from Kotlin (sealed by Android Keystore); the public key is the endpoint ID, shown as 64 hex chars (T9-friendly: 0-9 plus a-f on keys 2 and 3).
- `pair` accepts the partner ID with any separators, rejects invalid IDs and our own, persists it in `settings`.
- `DeviceListener` callbacks fire on tokio threads; Kotlin re-posts them to the main thread.

### Documents (`documents.rs`)
- Each document is one Automerge doc saved whole in `documents(id, shared, content)` after every change; loaded docs are cached.
- `DocumentKey { id, sharing }`: sharing is fixed when a document is first created; a stored private document is never sent or accepted by sync, whatever key is requested later.
- Ids are namespaced by app (`shopping/shared`). Apps never create containers at fixed keys both phones could create concurrently (Automerge keeps only one); put records under random keys at the root instead.
- `change` saves and wakes the partner link only when heads moved; edits that fail are rolled back.
- `stored_with_prefix` lists stored documents (local or created by partner sync) so apps can discover per-record documents such as shopping lists.
- Actors are managed by Automerge (`with_actor` is deprecated); every load uses a fresh actor.

### Partner link (`partner/`)
- One iroh endpoint (n0 preset: public relays plus DNS lookup) behind a `Router`; each protocol has its own ALPN. `callback/documents/1` syncs every shared document. Future realtime features (Tetris versus) register another ALPN on the same router.
- Incoming connections and every session on them are refused unless the remote ID equals the stored partner.
- The loop syncs on start, on local shared edits, on `sync_now`, on partner change and every 15 s; one connection is cached and reopened after errors.
- `session.rs`: the initiator sends a batch of Automerge sync messages for all shared docs, the responder applies and answers; stops on a round where both batches are empty. Unknown document IDs from the partner are created as shared.
- `wire.rs`: batch = `u32` count, then per entry `u16` id length, id, `u32` message length, message; limits bound memory.
- Tests: `session` over in-memory duplex streams; `device` runs two real endpoints on localhost with relay and DNS disabled.

## android/ (`:infrastructure`)
- Compiled with strict explicit API; everything public is a deliberate API. Re-exports `:bindings` (generated Kotlin for every crate, JNA, the native library).
- `CallbackApplication`: lazily opens the `Device` and forwards listener events to the foreground `CallbackActivity`.
- `IdentityVault`: 32 random bytes sealed with AES-GCM under a non-exportable Keystore key, stored in `noBackupFilesDir`; `keyStorage()` reports StrongBox / TEE / software (Android 12+).
- `CallbackActivity`: base for every screen. Opens the device on create (errors go to the footer) and exposes `device`. Screens override `refresh()` to re-read Rust state and redraw; it runs on every resume and on partner changes (`onDocumentsChanged`), because events only reach the foreground screen. `mutate { }` = run an action, report failures, refresh. `owned { }` = lazy Rust object closed in `onDestroy`. The footer shows the last key code and errors from `reportingFailures`.
- `Views.kt`: typed builders. Focusable views get the `Palette.FOCUS` highlight. `replaceChildren` restores focus to the same index after a list rebuild. `onKeys` binds key codes to actions on one view.
- `Theme.kt`: the only place colours, text sizes and spacing are defined.
- Manifest holds the network permissions; the hub merges it.
