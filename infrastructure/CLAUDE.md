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
- Ids are namespaced by app (`notes/<random hex>`). Apps never create containers at fixed keys both phones could create concurrently (Automerge keeps only one); put records under random keys at the root instead.
- `change` saves and wakes the partner link only when heads moved; edits that fail are rolled back.
- `stored_with_prefix` lists stored documents (local or created by partner sync) so apps can discover per-record documents such as notes.
- Actors are managed by Automerge (`with_actor` is deprecated); every load uses a fresh actor.

### Partner link (`partner/`)
- One iroh endpoint (n0 preset: public relays plus DNS lookup) behind a `Router`; each protocol has its own ALPN. `callback/documents/1` syncs every shared document. Future realtime features (Tetris versus) register another ALPN on the same router.
- Incoming connections and every session on them are refused unless the remote ID equals the stored partner.
- The loop syncs on start, on local shared edits, on `sync_now`, on partner change and every 15 s; one connection is cached and reopened after errors.
- `session.rs`: the initiator sends a batch of Automerge sync messages for all shared docs, the responder applies and answers; stops on a round where both batches are empty. Unknown document IDs from the partner are created as shared.
- `wire.rs`: batch = `u32` count, then per entry `u16` id length, id, `u32` message length, message; limits bound memory.
- Tests: `session` over in-memory duplex streams; `device` runs two real endpoints on localhost with relay and DNS disabled.

### Pairing (`pairing/`)
- Nearby pairing; typed `pair` stays as the fallback. `start_pairing` searches for 3 min: `beacon.rs` broadcasts `callback-pair/1 <endpoint id>` on UDP 47615 every second (plus `extra_beacon_targets`, used only by `tools/pair_emulators.sh`) and answers each beacon heard directly to its sender, so one-way broadcast still works.
- The lower endpoint ID initiates over ALPN `callback/pairing/1`; the responder accepts only while searching. Both IDs come from the authenticated iroh connection.
- `handshake.rs`: commit-then-reveal. Initiator sends blake3(nonce), responder sends its nonce, initiator reveals; the 8-digit code = blake3 derive-key over both IDs and nonces. A man in the middle gets one 1-in-10^8 guess per attempt. Nonces come from `/dev/urandom`.
- Nothing is saved until the user confirms the matching code on each phone (`confirm_pairing` then `pair`); each phone confirms independently.

### Journal (`journal/`)
- Debug and audit log, read only by Claude. Opened by `CallbackApplication`; folder shown on the Callback screen (SD card `Android/data/callback.hub/files/journal/` when Android sees it, else shared storage, else `filesDir`). Writing never fails the caller.
- Files `<13-digit unix ms>.cj`, UTF-8, appended unbuffered. A restart appends to the newest file if under 1 MiB; rotates at 1 MiB; oldest files deleted beyond 64 MiB total.
- Header `@ <format version> <unix ms>` on every open, rotation and backward clock jump; it sets the time base.
- Event `<ms since previous line, base36> <code> <fields>`; fields split on single spaces, escaped `\\` `\s` (space) `\n` `\r` `\t`.
- Apps record their own codes with `journal::record`; every code is listed here:

| Code | Fields | Event |
|---|---|---|
| `a` | apk modified unix ms, Android SDK, model, APK version name (absent before v0.1f) | process started |
| `k` | Android key code | key down (repeats included) |
| `v` / `h` | screen | screen shown / hidden |
| `x` | screen, exception | failure shown in the footer |
| `X` | thread, stack trace | uncaught Kotlin crash |
| `P` | location and message | Rust panic |
| `o` | | iroh endpoint bound |
| `p` / `u` | partner ID / none | paired / unpaired |
| `s` | role, changed 0/1 | sync session succeeded; role `i` initiator, `r` responder |
| `e` | role, reason | sync failed; role `b` = endpoint bind |
| `E` | role | sync failed with the same reason as the previous failure |
| `d` | cause, document ID, bytes | document saved; cause `c` created, `l` local edit, `r` received, `x` removed (bytes 0) |
| `qs` / `qn` | | nearby pairing started / cancelled |
| `qf` / `qc` | peer ID | peer heard (first time) / code shown |
| `qe` | reason | pairing attempt or search failed |
| `fa` / `fd` | day, kind, calories / entry ID, deleted 0/1 | fitness entry added / deleted |
| `tg` | score, lines, level | Tetris game over |
| `nc` | note ID, kind, icon, shared 0/1 | note created |
| `ne` / `nd` | note ID, icon / note ID | note edited / deleted |
| `nr` / `nx` | note ID / note ID, shared 0/1 | note restored / permadeleted (shared: hidden locally; private: document removed) |

## android/ (`:infrastructure`)
- Compiled with strict explicit API; everything public is a deliberate API. Re-exports `:bindings` (generated Kotlin for every crate, JNA, the native library).
- `CallbackApplication`: opens the journal and records start and uncaught crashes; lazily opens the `Device` and forwards listener events to the foreground `CallbackActivity`.
- `IdentityVault`: 32 random bytes sealed with AES-GCM under a non-exportable Keystore key, stored in `noBackupFilesDir`; `keyStorage()` reports StrongBox / TEE / software (Android 12+).
- `CallbackActivity`: base for every screen. Opens the device on create (errors go to the footer) and exposes `device`. Screens override `refresh()` to re-read Rust state and redraw; it runs on every resume and on partner changes (`onDocumentsChanged`), because events only reach the foreground screen. `mutate { }` = run an action, report failures, refresh. `owned { }` = lazy Rust object closed in `onDestroy`. An error line from `reportingFailures` shows above the soft-key bar until the next key press; screens, keys and failures are journaled.
- `keys/`: Callback keypad codes (`PhoneKey`) and the bottom soft-key bar; see `keys/CLAUDE.md`.
- `Views.kt`: typed builders. `selectable` views get the `Palette.FOCUS` highlight, and `Palette.SELECTED` while `isSelected`. `grid(columnsFitting(minDp))` + `gridCell()` give equal-width columns from the screen width; `pixelArt` scales a `drawable-nodpi` bitmap by a whole number with filtering off. `replaceChildren` restores focus to the same index after a list rebuild. `onKeys` binds key codes to actions on one view.
- `Theme.kt`: the only place colours, text sizes and spacing are defined.
- Manifest holds the network permissions (including Wi-Fi multicast for pairing beacons); the hub merges it.
