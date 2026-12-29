#!/usr/bin/env sh
# Regent one-line installer (macOS / Linux):
#   curl -fsSL https://raw.githubusercontent.com/Regent33/Regent/main/scripts/install.sh | sh
# Downloads the latest GitHub release for your OS/arch into ~/.regent/bin and
# links `regent` onto your PATH. Override the repo with REGENT_REPO=owner/repo.
#
# Everything is in functions, and the last line starts them: `sh` runs a script
# while it arrives, so a connection that broke halfway used to run half of it.
set -eu

REPO="${REGENT_REPO:-Regent33/Regent}"
HOME_DIR="${REGENT_HOME:-$HOME/.regent}"
BIN_DIR="${REGENT_BIN_DIR:-$HOME_DIR/bin}"
LINK_DIR="${REGENT_LINK_DIR:-$HOME/.local/bin}"
# The releases are built on Ubuntu 24.04.
NEEDS_GLIBC="2.39"

stop() {
  echo "✗ $*" >&2
  exit 1
}

# Is somebody here to answer? Not for the GUI installer's offline copy or a
# caller that opted out. `curl | sh` has the script itself on stdin, so the
# terminal is asked for by its name; CI, cron and the like have none.
has_person() {
  [ -z "${REGENT_LOCAL_ARCHIVE:-}${REGENT_NO_LAUNCH:-}" ] || return 1
  (exec </dev/tty) 2>/dev/null
}

find_platform() {
  case "$(uname -s)" in
    Darwin) os="macos" ;;
    Linux)  os="linux" ;;
    *) stop "Regent has no version for $(uname -s). You can build it from source: see the README." ;;
  esac
  case "$(uname -m)" in
    x86_64|amd64)  arch="x86_64" ;;
    arm64|aarch64) arch="aarch64" ;;
    *) stop "Regent has no version for $(uname -m). You can build it from source: see the README." ;;
  esac
  # Intel Macs cannot be served, and saying so beats a source build that ends in
  # a wall of linker errors: ONNX Runtime, which the engine embeds, publishes no
  # x86_64 macOS build any more. No Regent release has ever carried one.
  if [ "$os" = "macos" ] && [ "$arch" = "x86_64" ]; then
    stop "Regent does not support Intel Macs: its embedding engine (ONNX Runtime) has no version for them. Apple Silicon, Linux x86_64 and Windows x86_64 are supported."
  fi
}

# An older system got an install that could never start (Ubuntu 22.04, Debian 12).
check_glibc() {
  [ "$os" = linux ] || return 0
  have="$(getconf GNU_LIBC_VERSION 2>/dev/null | awk '{print $2}' || true)"
  if [ -z "$have" ]; then
    # Alpine's libc says its name. Any other that says nothing gets the benefit
    # of the doubt.
    case "$(ldd --version 2>&1 || true)" in
      *musl*) have="musl instead" ;;
      *) return 0 ;;
    esac
  elif awk -v have="$have" -v needs="$NEEDS_GLIBC" 'BEGIN {
      split(have, h, "."); split(needs, n, ".")
      exit !(h[1] + 0 > n[1] + 0 || (h[1] + 0 == n[1] + 0 && h[2] + 0 >= n[2] + 0)) }'; then
    return 0
  fi
  stop "This Linux is too old for Regent: it needs glibc $NEEDS_GLIBC or newer, and this system has $have. Ubuntu 24.04, Debian 13 and Fedora 40 are new enough. Nothing was installed."
}

# SHA-256 of a file as bare lowercase hex, using whatever is on the box. Prints
# nothing if none of the three tools exist — the caller treats that as "cannot
# verify" and fails closed rather than installing something it can't check.
sha256_hex() {
  if command -v sha256sum >/dev/null 2>&1; then
    sha256sum "$1" | awk '{print $1}'
  elif command -v shasum >/dev/null 2>&1; then
    shasum -a 256 "$1" | awk '{print $1}'
  elif command -v openssl >/dev/null 2>&1; then
    openssl dgst -sha256 "$1" | awk '{print $NF}'
  fi
}

# Verify $1 against the expected hex in $2. Fail closed: no tool, empty
# expectation, or mismatch all return non-zero so the caller aborts.
verify_sha256() {
  actual="$(sha256_hex "$1" | tr 'A-F' 'a-f')"
  if [ -z "$actual" ]; then
    echo "✗ cannot verify download: no sha256sum/shasum/openssl found" >&2
    return 1
  fi
  expected="$(printf '%s' "$2" | tr 'A-F' 'a-f')"
  [ -n "$expected" ] && [ "$actual" = "$expected" ]
}

# Secure rollout bridge: v0.1.1 predates sidecars, so pin its GitHub-provided
# asset digests. Future releases use their workflow-generated `.sha256` files.
legacy_sha256() {
  [ "$REPO" = "Regent33/Regent" ] || return 1
  case "$1" in
    regent-linux-x86_64.tar.gz) echo "2a71791dff528643f9f6dcaa9b438bd9a52d99f5a58e6fff223f4ebd30c8b5d8" ;;
    regent-macos-aarch64.tar.gz) echo "07b416fb368c7848f2d017b5ccc8f3a4cd2d0f19c5d5e0f8fd19f5458584fff5" ;;
    *) return 1 ;;
  esac
}

unpack() {
  tar -xzf "$1" -C "$BIN_DIR" || stop "The archive could not be unpacked into $BIN_DIR. Is the disk full?"
  chmod +x "$BIN_DIR/regent-cli" "$BIN_DIR/regent-deacon" \
    "$BIN_DIR/regent-voice-server" "$BIN_DIR/regent-gateway" 2>/dev/null || true
}

# Downloads, checks and unpacks the release. Returns 1, with the reason in $why,
# when there is none to use.
install_release() {
  asset="regent-${os}-${arch}.tar.gz"
  url="https://github.com/${REPO}/releases/latest/download/${asset}"
  echo "→ downloading ${asset} from ${REPO} (latest release)…"
  tmp="$(mktemp -d)" || stop "There is no room for temporary files."
  trap 'rm -rf "$tmp"' EXIT
  if ! http="$(curl -fSL --progress-bar -w '%{http_code}' "$url" -o "$tmp/$asset")"; then
    [ "$http" = 404 ] || stop "The download didn't work. Try again later. Nothing was installed."
    why="There is no Regent release for ${os}-${arch}."
    return 1
  fi
  if curl -fsSL "$url.sha256" -o "$tmp/$asset.sha256"; then
    expected="$(awk '{print $1; exit}' "$tmp/$asset.sha256")"
  else
    expected="$(legacy_sha256 "$asset" 2>/dev/null || true)"
    [ -z "$expected" ] || echo "✓ using the pinned v0.1.1 checksum for ${asset}"
  fi
  why="There is no valid checksum for ${asset}: refusing the archive."
  case "$expected" in *[!0-9a-fA-F]*|'') return 1 ;; esac
  [ "${#expected}" -eq 64 ] || return 1
  verify_sha256 "$tmp/$asset" "$expected" || return 1
  echo "✓ verified ${asset} (sha256)"
  unpack "$tmp/$asset"
}

# Regent's newest source, built here. Only after a yes: it takes long.
build_from_source() {
  echo "$why" >&2
  echo "Regent can be built here from his newest source code instead. That takes 20 minutes or more, and git, Rust and Bun."
  if [ "${REGENT_FROM_SOURCE:-}" != 1 ]; then
    has_person || stop "There is no terminal to ask on, so nothing was built. REGENT_FROM_SOURCE=1 builds without asking."
    printf 'Build it? [y/N] '
    read -r answer </dev/tty || answer=""
    case "$answer" in
      y|Y|yes|Yes|YES) ;;
      *) stop "Nothing was built." ;;
    esac
  fi
  command -v git   >/dev/null || stop "building needs git: https://git-scm.com"
  command -v cargo >/dev/null || stop "building needs Rust: https://rustup.rs"
  command -v bun   >/dev/null || stop "building needs Bun: https://bun.sh"
  src="${REGENT_SRC_DIR:-$HOME_DIR/src}"
  if [ -d "$src/.git" ]; then git -C "$src" pull --ff-only
  else git clone --depth 1 "https://github.com/${REPO}" "$src"; fi
  (cd "$src" && cargo build --release --locked -p regent-deacon -p regent-gateway)
  if [ "$os" = linux ]; then
    (cd "$src" && cargo build --release --locked -p regent-sandbox --bin regent-sandbox-bridge)
    cp "$src/target/release/regent-sandbox-bridge" "$BIN_DIR/"
  fi
  (cd "$src/src/regent-cli" && bun install --frozen-lockfile && bun run compile)
  cp "$src/target/release/regent-deacon" "$src/src/regent-cli/dist/regent-cli" \
     "$src/target/release/regent-gateway" "$BIN_DIR/"
  # Without a voice server everything but the microphone works, so that one may
  # fail. It loads its libraries from beside itself (rpath $ORIGIN): copied
  # alone, it could not start.
  if (cd "$src" && cargo build --release --locked -p regent-voice-server); then
    cp "$src/target/release/regent-voice-server" "$BIN_DIR/"
    cp "$src"/target/release/*sherpa*.so* "$src"/target/release/*onnxruntime*.so* "$BIN_DIR/" 2>/dev/null || true
  else
    echo "note: regent-voice-server did not build. Everything else is installed; the"
    echo "      microphone and Butler Mode need it."
  fi
}

# ffmpeg is only for the camera, and optional. It is not downloaded: the static
# builds there are for macOS and Linux have no fixed address with a fixed
# checksum, so nothing could verify them. The package manager is the safe source.
ffmpeg_hint() {
  [ -z "${REGENT_NO_FFMPEG:-}" ] && [ ! -x "$BIN_DIR/ffmpeg" ] || return 0
  command -v ffmpeg >/dev/null 2>&1 && return 0
  case "$os" in
    macos) echo "note: for camera capture, install ffmpeg: brew install ffmpeg" ;;
    *)     echo "note: for camera capture, install ffmpeg (e.g. sudo apt install ffmpeg)" ;;
  esac
}

# The link into LINK_DIR is what puts `regent` on PATH, so REGENT_NO_PATH (set
# by the GUI installer when "add to PATH" is unticked) skips it. The CLI finds
# the engine as a sibling binary, so both live in BIN_DIR either way.
link_command() {
  [ -z "${REGENT_NO_PATH:-}" ] || return 0
  ln -sf "$BIN_DIR/regent-cli" "$LINK_DIR/regent"
  echo "✓ linked: $LINK_DIR/regent"
  case ":$PATH:" in
    *":$LINK_DIR:"*) ;;
    *) echo "note: $LINK_DIR is not on PATH. Add this to your shell profile:"
       echo "  export PATH=\"$LINK_DIR:\$PATH\"" ;;
  esac
}

main() {
  find_platform
  check_glibc
  # A folder that is new or empty is his alone: uninstalling may take it whole.
  if [ "$HOME_DIR" != "$HOME/.regent" ] && [ -z "$(ls -A "$HOME_DIR" 2>/dev/null || true)" ]; then
    mkdir -p "$HOME_DIR"
    echo "Regent's own folder. Removing Regent with --purge deletes it." > "$HOME_DIR/.regent-home"
  fi
  mkdir -p "$BIN_DIR" "$LINK_DIR"
  # Offline: the GUI installer bundles the release and names it here. It is
  # trusted through the attested installer build, so its checksum isn't asked for.
  if [ -n "${REGENT_LOCAL_ARCHIVE:-}" ] && [ -f "$REGENT_LOCAL_ARCHIVE" ]; then
    echo "→ installing from local archive (offline): $REGENT_LOCAL_ARCHIVE"
    unpack "$REGENT_LOCAL_ARCHIVE"
  elif ! install_release; then
    build_from_source
  fi
  if [ "$os" = linux ] && [ -f "$BIN_DIR/regent-sandbox-bridge" ]; then
    chmod +x "$BIN_DIR/regent-sandbox-bridge"
  fi
  echo "✓ installed to $BIN_DIR"
  ffmpeg_hint
  link_command
  echo "If setup does not open here, run \`regent\` to start it."
  echo "Each provider keeps its own key: add or change them in Settings -> API keys, or with \`regent keys\`."
  # A person is driving: first-time setup now, not at the next launch.
  if [ -x "$BIN_DIR/regent-cli" ] && has_person; then
    echo "→ starting first-time setup…"
    "$BIN_DIR/regent-cli" setup </dev/tty
  fi
}

main "$@"
