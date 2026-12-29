#!/usr/bin/env sh
# Builds "Regent Setup" for Linux (AppImage) / macOS (dmg) — the mirror of
# build-setup.ps1, which owns the Windows/NSIS side:
#   sh src/regent-app/Installer/scripts/build-setup.sh
#
# No code signing here: there is no Authenticode equivalent gating Linux
# downloads, and provenance comes from the Sigstore attestation CI attaches.
# (macOS notarization is a future problem — it needs an Apple Developer ID.)
# Skip the slow payload rebuild with SKIP_PAYLOAD=1 when iterating on Setup.
set -eu

installer="$(cd "$(dirname "$0")/.." && pwd)"
cd "$installer"

if [ -z "${SKIP_PAYLOAD:-}" ]; then
  sh scripts/build-payload.sh
fi

bun install --frozen-lockfile
bun run tauri build

# Tauri packs this system's libwayland, and newer graphics drivers refuse an older
# one: the window stays empty (Fedora 45, Ubuntu 26.04). Every desktop has its
# own, so take it out and pack again with the tool Tauri downloaded.
if [ "$(uname -s)" = Linux ]; then
  (
    cd src-tauri/target/release/bundle/appimage
    out="$(ls -t ./*.AppImage | head -1)"
    rm -f ./*.AppDir/usr/lib/libwayland-*
    chmod -R a+rX ./*.AppDir
    # Newer Tauri keeps its tools beside the bundle, older ones in the cache.
    pack=./tools/linuxdeploy-plugin-appimage.AppImage
    [ -f "$pack" ] || pack="${XDG_CACHE_HOME:-$HOME/.cache}/tauri/linuxdeploy-plugin-appimage.AppImage"
    chmod +x "$pack"
    OUTPUT="$out" LDAI_OUTPUT="$out" "$pack" --appimage-extract-and-run --appdir ./*.AppDir
  )
fi

echo
echo "built:"
find src-tauri/target/release/bundle -type f -not -path '*/tools/*' \
  \( -name '*.AppImage' -o -name '*.dmg' \) -exec ls -lh {} \;
