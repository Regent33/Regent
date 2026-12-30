#!/usr/bin/env sh
# Which source does install-desktop.sh build? Only one it was told to use. The
# same cases as verify-install-desktop.ps1, below a scratch folder.
set -u
script="$(cd "$(dirname "$0")/.." && pwd)/install-desktop.sh"
work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT
fail=0
ok() { # <what> <output> <pattern it must have> <pattern it must not have>
  if printf '%s' "$2" | grep -Eq "$3" && ! printf '%s' "$2" | grep -Eq "$4"; then echo "  PASS $1"
  else fail=$((fail + 1)); echo "  FAIL $1"; printf '%s\n' "$2" | sed 's/^/       | /'; fi
}

mkdir -p "$work/stubs" "$work/person" "$work/empty"
for name in git cargo bun; do
  printf '#!/bin/sh\necho "%s $*"\n' "$name" > "$work/stubs/$name"; chmod +x "$work/stubs/$name"
done
# Something that looks like Regent's source, and says when it is used.
for name in stranger mine; do
  mkdir -p "$work/$name/docs/deep" "$work/$name/scripts" "$work/$name/src/regent-app/Desktop/src-tauri"
  echo '{}' > "$work/$name/src/regent-app/Desktop/src-tauri/tauri.conf.json"
  echo "echo RAN $name" > "$work/$name/scripts/install.sh"
  tr -d '\r' < "$script" > "$work/$name/scripts/install-desktop.sh"
done
own="$work/mine/scripts/install-desktop.sh"
# The engine it looks for is never there, so it ends before it writes a profile.
in_folder() { ( cd "$1" && shift && HOME="$work/person" PATH="$work/stubs:$PATH" \
  REGENT_BIN_DIR="$work/person/bin" REGENT_SRC_DIR="$work/person/src" sh "$@" 2>&1 ); }

for cwd in stranger stranger/docs/deep empty; do
  out="$(in_folder "$work/$cwd" < "$own")"
  ok "the one-liner runs nothing from where you stand: $cwd" "$out" 'git clone' 'RAN'
done
ok 'started as a file it builds its own checkout' \
  "$(in_folder "$work/mine" scripts/install-desktop.sh)" 'RAN mine' 'git clone'
ok 'its own also when you stand in another one' "$(in_folder "$work/stranger" "$own")" 'RAN mine' 'git clone'
ok 'a folder that you name is used' \
  "$(in_folder "$work/empty" -s -- --source "$work/mine" < "$own")" 'RAN mine' 'git clone'
ok 'it stops at a wrong one' "$(in_folder "$work/stranger" "$own" --source "$work/empty")" 'needs a folder' 'RAN|clone'
ok 'it stops when none is named' "$(in_folder "$work/stranger" "$own" --source)" 'needs a folder' 'RAN|clone'
[ ! -e "$work/person/.zprofile" ] && [ ! -e "$work/person/.bash_profile" ] || { echo '  FAIL a profile was written'; fail=1; }
echo "verify-install-desktop.sh: $fail failed"
[ "$fail" -eq 0 ]
