#!/usr/bin/env bash
source "$(dirname "$0")/lib.sh"

"$REPO_ROOT/gradlew" -p "$REPO_ROOT" --quiet :hub:assembleRelease
version="$(head -n 1 "$REPO_ROOT/PLANS.md" | cut -d: -f1)"
mkdir -p "$REPO_ROOT/dist"
cp "$(hub_apk release)" "$REPO_ROOT/dist/callback-$version.apk"
ls -l "$REPO_ROOT/dist"
