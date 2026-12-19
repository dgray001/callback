#!/usr/bin/env bash
source "$(dirname "$0")/lib.sh"

serial="$(emulator_serial "${1:-0}")"
foreground="$("$ADB" -s "$serial" shell dumpsys activity activities \
    | grep -E 'topResumedActivity|mResumedActivity' \
    | grep -m1 -oE "$HUB_PACKAGE/[A-Za-z0-9_.]+" || true)"

"$REPO_ROOT/gradlew" -p "$REPO_ROOT" --quiet :hub:assembleDebug
"$ADB" -s "$serial" install -r "$(hub_apk debug)"
if [[ -n "$foreground" ]]; then
    "$ADB" -s "$serial" shell am start -n "$foreground"
fi
