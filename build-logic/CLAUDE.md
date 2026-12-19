# build-logic

Included build holding typed convention plugins; module build files contain only `plugins { id("callback.<role>") }`.

- `ConventionPlugins.kt`, one plugin per module role:
  - `callback.bindings` (`:bindings`): Android library, `api` JNA, Rust build + bindgen.
  - `callback.infrastructure` (`:infrastructure`): Android library, strict explicit API, `api(:bindings)`.
  - `callback.app` (each `:<app>`): Android library depending on `:infrastructure`.
  - `callback.hub` (`:hub`): the application; applicationId `callback.hub`, depends on every project under `apps/`, release signed with the debug keystore, release packages arm64 only.
- `AndroidConventions.kt`: namespace `callback.<project>`, SDK levels and NDK from the version catalog, Java 17, lint and Kotlin warnings as errors, ktlint.
- Lint disables: SDK-age and newer-version checks (time-dependent; target 33 is deliberate for AppSupport) and i18n checks (English-only, two users).
- `RustBindings.kt`: per variant, `cargoNdkBuild<Variant>` builds `callback-hub` (debug: profile `android-debug` without LTO, arm64 + x86_64; release: `release`, arm64 only), deletes dependency `.so` files cargo-ndk copies, then `uniffiBindgen<Variant>` generates Kotlin for every crate from the arm64 library. Both are registered as generated jniLibs / Kotlin sources.
- The cargo task gets the NDK from AGP and puts `.toolchain/cargo/bin` on its own `PATH`, so a bare `./gradlew` works once `tools/setup.sh` has written `local.properties`.
- Generated bindings lack visibility modifiers, which is why `:bindings` is its own module without explicit API.
- Release profile keeps symbols (`strip = "debuginfo"`) because UniFFI reads metadata from the `.so`; AGP strips at packaging.
