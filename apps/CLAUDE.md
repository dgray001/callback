# apps

Each `od_<name>/` is created by `tools/new_app.sh`; the `od_` prefix groups the apps in the launcher. Apps are auto-included by Gradle and Cargo, and bundled into the hub APK.

## Anatomy
- `rust/` crate `callback-od-<name>` (plain `lib`, linked by `hub/rust`): the app's FFI surface in `lib.rs`, logic in sibling modules with unit tests.
- `android/` library module `:od_<name>`: package `callback.od.<name>`, launcher `<Name>Activity` labelled `od_<name>` extends `CallbackActivity`, declared in the module manifest with its own label and `taskAffinity`. Bindings import from `uniffi.callback_od_<name>`.

## FFI patterns
- State lives in one `#[derive(uniffi::Object)]` per app, constructed with `#[uniffi::constructor] fn new`; Kotlin holds it with `by owned { }`, which creates it lazily and closes it in `onDestroy`.
- Data shared with the partner lives in `Documents` from `device.documents()` (see `infrastructure/CLAUDE.md`); the app owns its document IDs and record layout.
- Phone-only relational data may use its own `Database` file via `CallbackActivity.databasePath` with its own `MIGRATIONS`.
- Input validation and parsing happen in Rust; mutators return `bool` ("applied") instead of erroring on bad input.
- Read methods return whole snapshots (records) so Kotlin re-renders from one value; no Kotlin-side caching of Rust state.
- Kotlin screens build views once in `createContent`, redraw everything in `refresh()`, and route every user action through `mutate { }`; never render from `createContent`. Per-row keys (e.g. Clear deletes) use `onKeys`; show the keys in a caption line.
- Journal app events with `journal::record(code, fields)` after a mutation succeeds; register the code in `infrastructure/CLAUDE.md`.
- `Vec<u8>` arrives as `ByteArray` (`&[u8]` would be a `ByteBuffer`), integers as unsigned Kotlin types; convert only at draw time.
