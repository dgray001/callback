#!/usr/bin/env bash
source "$(dirname "$0")/lib.sh"
cd "$REPO_ROOT"

app="${1:?usage: tools/new_app.sh od_<lowercase_name> [Label]}"
label="${2:-$app}"
[[ "$app" =~ ^od_[a-z][a-z0-9]*$ ]] || { echo "app name must match ^od_[a-z][a-z0-9]*$" >&2; exit 1; }
[[ ! -e "apps/$app" ]] || { echo "apps/$app already exists" >&2; exit 1; }

base="${app#od_}"
activity="${base^}Activity"
crate="callback-${app//_/-}"
mkdir -p "apps/$app/rust/src" "apps/$app/android/src/main/kotlin/callback/od/$base"
sed "s/callback-od-tetris/$crate/" apps/od_tetris/rust/Cargo.toml > "apps/$app/rust/Cargo.toml"
echo "uniffi::setup_scaffolding!();" > "apps/$app/rust/src/lib.rs"
sed -i "/^callback-infrastructure.workspace = true$/a $crate = { path = \"../../apps/$app/rust\" }" hub/rust/Cargo.toml
echo "pub use callback_$app;" >> hub/rust/src/lib.rs
cp apps/od_tetris/android/build.gradle.kts "apps/$app/android/"
sed -e "s/TetrisActivity/$activity/" -e "s/\"od_tetris\"/\"$label\"/" -e "s/callback\.hub\.od_tetris/callback.hub.$app/" \
    apps/od_tetris/android/src/main/AndroidManifest.xml > "apps/$app/android/src/main/AndroidManifest.xml"
cat > "apps/$app/android/src/main/kotlin/callback/od/$base/$activity.kt" <<EOF
package callback.od.$base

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
