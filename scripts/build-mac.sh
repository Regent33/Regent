#!/usr/bin/env sh
# Regent for a Mac: one Regent.app with the engine, the voice, messaging and the
# terminal program inside, in a .dmg to drag it out of. Everything finds the
# others beside itself (Contents/MacOS), so there is nothing to install.
#   sh scripts/build-mac.sh      on an Apple Silicon Mac
# Not notarized: that needs an Apple Developer ID. Until then macOS asks once more
# before it opens a downloaded one.
set -eu
[ "$(uname -s)" = Darwin ] || { echo "only on a Mac" >&2; exit 1; }
repo="$(cd "$(dirname "$0")/.." && pwd)"
app="$repo/src/regent-app/Desktop"
beside="$app/src-tauri/mac-programs"

cd "$repo"
[ -n "${SKIP_ENGINE:-}" ] || cargo build --locked --release -p regent-deacon -p regent-gateway -p regent-voice-server
(cd src/regent-cli && bun install --frozen-lockfile && bun run compile)

rm -rf "$beside" && mkdir -p "$beside"
cp target/release/regent-deacon target/release/regent-gateway target/release/regent-voice-server \
   src/regent-cli/dist/regent-cli "$beside/"
for lib in target/release/*sherpa*.dylib target/release/*onnxruntime*.dylib; do
  [ -e "$lib" ] && cp "$lib" "$beside/"
done
ls "$beside"/*sherpa*.dylib >/dev/null 2>&1 || { echo "no speech library in target/release: the voice would not start" >&2; exit 1; }
# Every program inside is signed before the app around it is.
for program in "$beside"/*; do codesign --force --sign - "$program"; done

cd "$app"
bun install --frozen-lockfile
files=$(for program in "$beside"/*; do
  name=$(basename "$program"); printf '"MacOS/%s":"mac-programs/%s",' "$name" "$name"
done)
bun run tauri build --bundles app,dmg --config \
  "{\"bundle\":{\"macOS\":{\"minimumSystemVersion\":\"13.4\",\"signingIdentity\":\"-\",\"files\":{${files%,}}}}}"
find src-tauri/target/release/bundle -maxdepth 2 \( -name '*.dmg' -o -name '*.app' \) -exec du -sh {} \;
