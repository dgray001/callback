#!/usr/bin/env bash
source "$(dirname "$0")/lib.sh"

instance="${1:-0}"
avd="$(avd_name "$instance")"
avd_config="$ANDROID_AVD_HOME/$avd.avd/config.ini"

if [[ ! -f "$avd_config" ]]; then
    echo no | "$SDK_ROOT/cmdline-tools/latest/bin/avdmanager" create avd --name "$avd" --package "$SYSTEM_IMAGE"
    cat >> "$avd_config" <<EOF
hw.keyboard=yes
hw.dPad=yes
hw.lcd.width=480
hw.lcd.height=640
hw.lcd.density=240
EOF
fi

exec "$SDK_ROOT/emulator/emulator" -avd "$avd" -port "$(emulator_port "$instance")" -no-snapshot-save \
    -skindir "$REPO_ROOT/tools/skin" -skin callback
