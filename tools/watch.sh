#!/usr/bin/env bash
source "$(dirname "$0")/lib.sh"

instance="${1:-0}"
command -v inotifywait > /dev/null || { echo "watch.sh needs inotify-tools" >&2; exit 1; }

while true; do
    "$REPO_ROOT/tools/install.sh" "$instance" || echo "build failed; waiting for the next change" >&2
    inotifywait -qq -r -e close_write,create,delete,move --exclude '/(build|\.gradle|\.kotlin)/' \
        "$REPO_ROOT/infrastructure" "$REPO_ROOT/apps" "$REPO_ROOT/hub" "$REPO_ROOT/build-logic" "$REPO_ROOT/gradle"
done
