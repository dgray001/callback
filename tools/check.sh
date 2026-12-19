#!/usr/bin/env bash
source "$(dirname "$0")/lib.sh"
cd "$REPO_ROOT"

cargo fmt --all
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace --quiet
./gradlew --quiet ktlintFormat
./gradlew --quiet ktlintCheck lint assembleDebug
echo "check passed"
