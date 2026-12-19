Callback Apps

## Dev Use

Requirements: rustup, JDK 21, curl, unzip, inotify-tools. Everything else installs into `.toolchain/` via `tools/setup.sh`.

```bash
tools/setup.sh                  # once: Android SDK, NDK, emulator image, cargo-ndk, Rust targets
tools/check.sh                  # format, lint, test, build
tools/dev.sh [instance]         # boot emulator callback-<instance> if needed, install the Callback APK
tools/watch.sh [instance]       # reinstall on every source change, reopening the screen you were on
tools/install.sh [instance]     # build and install once
tools/emulator.sh [instance]    # boot only; console port 5580 + 2 * instance
tools/dist.sh                   # dist/callback.apk (release, arm64) for the phone
tools/new_app.sh <name> [Label]
```

Two emulators (`tools/dev.sh 0` and `tools/dev.sh 1`) act as the two phones for sync testing.

Sideload: copy `dist/callback.apk` to the phone over USB-C or microSD and open it. Updates keep data only when signed by the same debug keystore in `.toolchain/android-user/`; back that file up.
