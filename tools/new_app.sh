#!/usr/bin/env bash
source "$(dirname "$0")/lib.sh"
cd "$REPO_ROOT"

app="${1:?usage: tools/new_app.sh <lowercase_name> [Label]}"
label="${2:-${app^}}"
[[ "$app" =~ ^[a-z][a-z0-9]*$ ]] || { echo "app name must match ^[a-z][a-z0-9]*$" >&2; exit 1; }
[[ ! -e "apps/$app" ]] || { echo "apps/$app already exists" >&2; exit 1; }

activity="${app^}Activity"
mkdir -p "apps/$app/rust/src" "apps/$app/android/src/main/kotlin/callback/$app"
sed "s/callback-tetris/callback-$app/" apps/tetris/rust/Cargo.toml > "apps/$app/rust/Cargo.toml"
echo "uniffi::setup_scaffolding!();" > "apps/$app/rust/src/lib.rs"
sed -i "/^callback-infrastructure.workspace = true$/a callback-$app = { path = \"../../apps/$app/rust\" }" hub/rust/Cargo.toml
echo "pub use callback_$app;" >> hub/rust/src/lib.rs
cp apps/tetris/android/build.gradle.kts "apps/$app/android/"
sed -e "s/TetrisActivity/$activity/" -e "s/\"Tetris\"/\"$label\"/" -e "s/callback\.hub\.tetris/callback.hub.$app/" \
    apps/tetris/android/src/main/AndroidManifest.xml > "apps/$app/android/src/main/AndroidManifest.xml"
cat > "apps/$app/android/src/main/kotlin/callback/$app/$activity.kt" <<EOF
package callback.$app

import android.view.View
import callback.infrastructure.CallbackActivity
import callback.infrastructure.TextSizeSp
import callback.infrastructure.label

class $activity : CallbackActivity() {
    override fun createContent(): View = label("$label", TextSizeSp.TITLE)
}
EOF
[[ -e ".claude/$app.md" ]] || echo "$label app." > ".claude/$app.md"
echo "Created apps/$app. Add \"$app\" to .claude/projects.json, then run tools/check.sh."
