#!/usr/bin/env bash
source "$(dirname "$0")/lib.sh"

instance="${1:-0}"
serial="$(emulator_serial "$instance")"
log="$REPO_ROOT/build/emulator-$instance.log"

if [[ "$("$ADB" -s "$serial" get-state 2>/dev/null)" != device ]]; then
    mkdir -p "$(dirname "$log")"
    setsid "$REPO_ROOT/tools/emulator.sh" "$instance" > "$log" 2>&1 &
fi

"$ADB" -s "$serial" wait-for-device shell 'until [ "$(getprop sys.boot_completed)" = 1 ]; do sleep 1; done'
"$REPO_ROOT/tools/install.sh" "$instance"
echo "Callback installed on $serial"
