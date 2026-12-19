# hub

Bundles every app into one APK (`callback.hub`) so all apps share one identity, one pairing and one partner connection.

- `rust/` (`callback-hub`): the only `cdylib`. It `pub use`s infrastructure and each app crate so their FFI symbols are exported from `libcallback_hub.so`. `tools/new_app.sh` adds new apps here.
- `bindings/` (`:bindings`): builds the native library per variant and generates Kotlin for every crate from it. No hand-written code.
- `android/` (`:hub`): the application module. Depends on `:infrastructure` and on every Gradle project under `apps/` automatically. Uses `CallbackApplication` and holds `SettingsActivity` (identity, key storage, log folder, nearby pairing with code confirmation, pairing by ID, sync status).
- Each app's manifest declares its own launcher activity with its own `taskAffinity`, so every app is a separate icon and task.
- Release is signed with the debug keystore in `.toolchain/android-user/` so the phone can update in place; losing that keystore means uninstalling (and re-pairing) on the phones.
