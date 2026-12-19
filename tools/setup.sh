#!/usr/bin/env bash
source "$(dirname "$0")/lib.sh"

readonly CMDLINE_TOOLS_URL="https://dl.google.com/android/repository/commandlinetools-linux-17093898_latest.zip"
readonly CARGO_NDK_VERSION="4.1.2"

if [[ ! -x "$SDKMANAGER" ]]; then
    download="$(mktemp -d)"
    curl -fL -o "$download/cmdline-tools.zip" "$CMDLINE_TOOLS_URL"
    unzip -q "$download/cmdline-tools.zip" -d "$download"
    mkdir -p "$SDK_ROOT/cmdline-tools"
    mv "$download/cmdline-tools" "$SDK_ROOT/cmdline-tools/latest"
    rm -rf "$download"
fi

"$SDKMANAGER" --licenses < <(yes) > /dev/null
"$SDKMANAGER" platform-tools emulator "platforms;android-$(catalog_version compile-sdk)" \
    "ndk;$(catalog_version ndk)" "$SYSTEM_IMAGE"

if [[ ! -x "$TOOLCHAIN_ROOT/cargo/bin/cargo-ndk" ]]; then
    cargo install --locked --version "$CARGO_NDK_VERSION" --root "$TOOLCHAIN_ROOT/cargo" cargo-ndk
fi
(cd "$REPO_ROOT" && rustup toolchain install)
echo "sdk.dir=$SDK_ROOT" > "$REPO_ROOT/local.properties"
echo "toolchain ready in $TOOLCHAIN_ROOT"
