#!/usr/bin/env sh
# Regent uninstaller (macOS / Linux) — mirror image of install.sh:
#   curl -fsSL https://raw.githubusercontent.com/Regent33/Regent/main/scripts/uninstall.sh | sh
# Stops Regent processes, removes ~/.regent/bin, the `regent` link and what
# starts the gateway when you sign in.
# Your data in ~/.regent (config, keys, sessions, memory) is KEPT unless you
# pass --purge (or set REGENT_PURGE=1 when piping through sh).
# Idempotent: safe to run twice, or after a partial install.
set -eu

HOME_DIR="${REGENT_HOME:-$HOME/.regent}"
HOME_DIR="${HOME_DIR%/}"
BIN_DIR="${REGENT_BIN_DIR:-$HOME_DIR/bin}"
LINK_DIR="${REGENT_LINK_DIR:-$HOME/.local/bin}"
PURGE="${REGENT_PURGE:-0}"
[ "${1:-}" = "--purge" ] && PURGE=1
# Set when something that had to go is still there.
LEFT=0

# Setup may have pointed the data elsewhere (~/.regent/.home).
DATA_DIR="$HOME_DIR"
if [ -f "$HOME_DIR/.home" ]; then
  redirected="$(tr -d '\r\n' < "$HOME_DIR/.home" 2>/dev/null || true)"
  [ -n "$redirected" ] && DATA_DIR="${redirected%/}"
fi

# May this folder go whole? The usual one, and one that was made for Regent
# alone. One that you named (REGENT_HOME, REGENT_BIN_DIR) or that he moved into
# may hold files of yours: there, only what is his goes.
goes_whole() {
  [ "$1" = "$HOME/.regent" ] || [ -f "$1/.regent-home" ]
}

# Your ChatGPT sign-in is in this computer's key store, not in the folder.
if [ "$PURGE" = "1" ] && [ -x "$BIN_DIR/regent-cli" ]; then
  REGENT_HOME="$DATA_DIR" "$BIN_DIR/regent-cli" providers logout chatgpt >/dev/null 2>&1 || true
fi

# 1) Stop running Regent processes. Works while things are mid-run; ignores
#    what's already gone. The gateway's pid file is his; no other one is.
rm -f "$HOME_DIR/gateway.pid" "$DATA_DIR/gateway.pid"
# `pkill -x` matched on NAME alone, so uninstalling one Regent stopped another
# install's daemons. Stopping processes exists to unlock the files about to be
# deleted, and only a process running FROM this tree can lock them. Where the
# image path is readable (/proc on Linux, `ps -o comm=` on macOS) it decides;
# where it is not, we stop it as before rather than leave a lock behind.
regent_exe_path() {
  _exe=""
  [ -r "/proc/$1/exe" ] && _exe="$(readlink -f "/proc/$1/exe" 2>/dev/null || true)"
  [ -n "$_exe" ] || _exe="$(ps -p "$1" -o comm= 2>/dev/null || true)"
  case "$_exe" in
    */*) printf '%s' "$_exe" ;;
    *) printf '' ;;  # a bare name (Linux `comm`) tells us nothing
  esac
}

# Exact-name matching that holds on procps, macOS AND busybox.
#
# `pgrep -x` is not portable. On a busybox userland (Alpine, most minimal
# container images) `pgrep -x regent-deacon` matches NOTHING for a process
# whose /proc/<pid>/comm is exactly `regent-deacon`, while a loose `pgrep`
# matches it — verified directly. So `-x` alone quietly turned this whole loop
# into a no-op there, and nothing was ever stopped before the files were
# deleted. Loose matching alone is too eager, so fall back to it and require an
# exact `comm`; where /proc is absent (macOS) `-x` already works.
regent_pids() {
  # Linux keeps 15 letters of a program's name (`regent-voice-se`), macOS 16.
  _name="$(printf '%.15s' "$1")"
  _rest=""; [ "$_name" = "$1" ] || _rest=".*"
  _pids="$(pgrep -x "$_name$_rest" 2>/dev/null || true)"
  if [ -n "$_pids" ]; then
    printf '%s' "$_pids"
    return
  fi
  for _p in $(pgrep "$_name" 2>/dev/null || true); do
    [ "$(cat "/proc/$_p/comm" 2>/dev/null || true)" = "$_name" ] && printf '%s ' "$_p"
  done
}
for name in regent-deacon regent-gateway regent-voice-server regent-cli; do
  for pid in $(regent_pids "$name"); do
    exe="$(regent_exe_path "$pid")"
    case "$exe" in
      "$BIN_DIR"/* | "$HOME_DIR"/* | "")
        kill "$pid" 2>/dev/null && echo "→ stopped $name (pid $pid)" || true ;;
      *)
        echo "→ left $name (pid $pid) running: it belongs to another Regent install" ;;
    esac
  done
done

# 2) Remove binaries (`regent update` keeps newer ones in versions) + shim link.
whole=0
[ "$BIN_DIR" = "$HOME_DIR/bin" ] && goes_whole "$HOME_DIR" && whole=1
for dir in "$BIN_DIR" "$HOME_DIR/versions"; do
  [ -d "$dir" ] || continue
  if [ "$whole" = 1 ]; then
    rm -rf "$dir" || true
  else
    rm -f "$dir"/regent "$dir"/regent-* "$dir"/*onnxruntime* "$dir"/*sherpa-onnx* "$dir"/libcargs* || true
    for version in "$dir"/*/; do
      [ -e "${version}regent-cli" ] || continue
      rm -rf "$version" || true
    done
    rmdir "$dir" 2>/dev/null || true
  fi
  if [ ! -e "$dir" ]; then
    echo "✓ removed $dir"
  elif [ "$whole" = 0 ] && [ ! -e "$dir/regent-cli" ] && [ ! -e "$dir/regent-deacon" ]; then
    echo "✓ removed Regent from $dir (your other files in it stay)"
  else
    echo "! could not remove all of $dir" >&2
    LEFT=1
  fi
done
# Only remove the link if it is ours (points into BIN_DIR) or is dangling. The
# comment already said so; the code removed ANY symlink of that name, so
# uninstalling one install took away the `regent` command belonging to another.
OUR_LINK=0
if [ -L "$LINK_DIR/regent" ]; then
  target="$(readlink "$LINK_DIR/regent" 2>/dev/null || true)"
  case "$target" in
    "$BIN_DIR"/*)
      rm -f "$LINK_DIR/regent"
      OUR_LINK=1
      echo "✓ removed $LINK_DIR/regent" ;;
    *)
      if [ ! -e "$LINK_DIR/regent" ]; then
        rm -f "$LINK_DIR/regent"
        echo "✓ removed the dangling $LINK_DIR/regent"
      else
        echo "kept $LINK_DIR/regent: it points at $target, not this install"
      fi ;;
  esac
fi

# What `regent gateway enable` made: one small file that starts the gateway when
# you sign in. The program it names says whose it is: another install keeps its
# own, also when both use the same home.
starts_us() {
  grep -qF -e "$BIN_DIR/" -e "$HOME_DIR/versions/" "$1" && return 0
  [ "$OUR_LINK" = 1 ] && grep -qF -e "$LINK_DIR/regent\"" -e "$LINK_DIR/regent<" "$1"
}
for entry in "$HOME/Library/LaunchAgents"/ai.regent.regent-gateway*.plist \
  "${XDG_CONFIG_HOME:-$HOME/.config}/autostart"/regent-gateway*.desktop; do
  [ -f "$entry" ] && starts_us "$entry" || continue
  rm -f "$entry" || true
  if [ -e "$entry" ]; then
    echo "! could not remove $entry" >&2
    LEFT=1
  else
    echo "✓ removed $entry (it started the gateway when you signed in)"
  fi
done

# 3) Data: keep by default, delete on --purge (includes ~/.regent/src).
if [ "$PURGE" = "1" ]; then
  set -- "$HOME_DIR"
  [ "$DATA_DIR" = "$HOME_DIR" ] || set -- "$HOME_DIR" "$DATA_DIR"
  for dir in "$@"; do
    [ -e "$dir" ] || continue
    if goes_whole "$dir"; then
      rm -rf "$dir"
      echo "✓ purged $dir (config, keys, sessions, memory, source checkout)"
    else
      echo "! kept $dir: it may hold files of yours. Regent's config, keys, chats and memory are in it; delete them by hand."
      LEFT=1
    fi
  done
  echo "  Connectors you signed in to are still in this computer's key store, under \"Regent.MCP\". Remove them there if you had any."
else
  if [ -d "$DATA_DIR" ]; then
    echo "kept your data at $DATA_DIR (config, keys, sessions, memory)."
    echo "  to delete it too: uninstall.sh --purge   (or: rm -rf $DATA_DIR)"
  fi
fi

# The separate Regents (`regent space`) are at one fixed place, beside the
# usual home. Another home, such as a test's, must never take them along.
PROFILES="$HOME/.regent-profiles"
names="$(ls "$PROFILES" 2>/dev/null | tr '\n' ' ' || true)"
if [ -n "$names" ]; then
  if [ "$PURGE" = "1" ] && [ "$HOME_DIR" = "$HOME/.regent" ]; then
    echo "→ purging your separate Regents too, with their keys and chats: $names"
    rm -rf "$PROFILES"
    echo "✓ purged $PROFILES"
  else
    echo "kept your separate Regents in $PROFILES: $names"
  fi
fi

if [ "$LEFT" = 1 ]; then
  echo "! Regent is not completely gone: what is marked with ! above is still there." >&2
  exit 1
fi
echo "✓ Regent uninstalled"
