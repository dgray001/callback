#!/usr/bin/env bash
set -euo pipefail

readonly REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
readonly TOOLCHAIN_ROOT="$REPO_ROOT/.toolchain"
readonly SDK_ROOT="$TOOLCHAIN_ROOT/android-sdk"
readonly ADB="$SDK_ROOT/platform-tools/adb"
readonly SDKMANAGER="$SDK_ROOT/cmdline-tools/latest/bin/sdkmanager"
readonly SYSTEM_IMAGE="system-images;android-33;default;x86_64"
readonly EMULATOR_BASE_PORT=5580
readonly HUB_PACKAGE="callback.hub"

export ANDROID_HOME="$SDK_ROOT"
export ANDROID_USER_HOME="$TOOLCHAIN_ROOT/android-user"
export ANDROID_AVD_HOME="$ANDROID_USER_HOME/avd"
export GRADLE_USER_HOME="$TOOLCHAIN_ROOT/gradle"
export PATH="$TOOLCHAIN_ROOT/cargo/bin:$PATH"

catalog_version() { grep -E "^$1 = " "$REPO_ROOT/gradle/libs.versions.toml" | cut -d'"' -f2; }

avd_name() { echo "callback-$1"; }
emulator_port() { echo $((EMULATOR_BASE_PORT + 2 * $1)); }
emulator_serial() { echo "emulator-$(emulator_port "$1")"; }
hub_apk() { echo "$REPO_ROOT/hub/android/build/outputs/apk/$1/hub-$1.apk"; }
