#!/usr/bin/env bash
source "$(dirname "$0")/lib.sh"

readonly BEACON_PORT=47615
readonly HOST_FROM_EMULATOR="10.0.2.2"
readonly FILES_DIR="/sdcard/Android/data/$HUB_PACKAGE/files"

relay_port() { echo $((BEACON_PORT + 1 + $1)); }

for instance in 0 1; do
    serial="$(emulator_serial "$instance")"
    "$ADB" -s "$serial" shell am start -W -n "$HUB_PACKAGE/.SettingsActivity" > /dev/null
    "$ADB" -s "$serial" emu redir add "udp:$(relay_port "$instance"):$BEACON_PORT"
done
for instance in 0 1; do
    target="$HOST_FROM_EMULATOR:$(relay_port $((1 - instance)))"
    "$ADB" -s "$(emulator_serial "$instance")" shell "echo $target > $FILES_DIR/beacon-targets"
done
