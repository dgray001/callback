#!/usr/bin/env bash
source "$(dirname "$0")/lib.sh"

"$REPO_ROOT/gradlew" -p "$REPO_ROOT" --quiet :hub:assembleRelease
mkdir -p "$REPO_ROOT/dist"
rm -f "$REPO_ROOT"/dist/*.apk
cp "$(hub_apk release)" "$REPO_ROOT/dist/callback.apk"
ls -l "$REPO_ROOT/dist"
