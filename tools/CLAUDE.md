# tools

All scripts source `lib.sh` (repo root, emulator naming, hub APK paths); add shared shell helpers there. `lib.sh` exports `ANDROID_HOME`, `ANDROID_USER_HOME`, `GRADLE_USER_HOME` and `PATH` so the toolchain (SDK, AVDs, debug keystore, Gradle caches, cargo-ndk) lives in the gitignored `.toolchain/`, never in `$HOME`.

- `setup.sh`: idempotent; installs the SDK packages (versions read from the catalog), cargo-ndk and the `rust-toolchain.toml` targets, and writes `local.properties`.
- `check.sh`: rustfmt, clippy `-D warnings`, `cargo test`, ktlint format + check, Android lint, `assembleDebug`.
- `emulator.sh [instance]`: AVD `callback-<instance>` (Android 13, no Google APIs, hardware keys + D-pad) on console port `5580 + 2 * instance`, clear of the default 5554 range other projects use.
- `skin/callback/`: emulator skin used by `emulator.sh`; one window with the screen above a clickable Callback keypad. Buttons send what the phone sends (left soft `back`, right soft `soft-left` (the emulator sends Menu for that name; `menu` sends nothing), Call/End `phone-dial`/`phone-hangup`, Commodore `home`, `*`/`#` `STAR`/`POUND`: symbol names are upper case like the emulator's built-in skin); F1/F3 are drawn but inert. `layout` coordinates are in skin pixels; the display part must match the AVD's 480x640 `hw.lcd` size. The PC keyboard still works (arrows, Enter, digits, Esc = Back).
- `dev.sh [instance]`: boots that emulator in the background if it is offline (log in `build/emulator-<instance>.log`), waits for boot, then runs `install.sh`.
- `install.sh [instance]`: notes the foreground `callback.hub` activity, builds and installs the debug APK on that emulator's serial only, then reopens that activity.
- `watch.sh [instance]`: runs `install.sh`, then waits on inotify for changes under infrastructure, apps, hub, build-logic or the catalog; a failed build keeps watching.
- `pair_emulators.sh`: emulators cannot see each other's broadcasts, so it opens the Callback screen on instances 0 and 1, relays UDP host ports 47616/47617 to each emulator's beacon port, and writes the other's relay into `beacon-targets` in the app's files folder.
- `dist.sh`: release APK (arm64, LTO) to `dist/callback-<PLANS.md line 1 version>.apk` for sideloading; older APKs stay. The APK's `versionName` is that version and `versionCode` is always 1, so any older APK installs over a newer one. Run it after committing so the name matches the contents.
- `new_app.sh od_<name> [Label]`: scaffolds `apps/od_<name>` from od_tetris' build files, registers the crate in `hub/rust`; never overwrites an existing `.claude/<name>.md`.
- `uniffi-bindgen/`: pinned bindgen binary used by the Gradle `uniffiBindgen<Variant>` tasks.
