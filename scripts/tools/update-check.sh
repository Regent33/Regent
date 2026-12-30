#!/usr/bin/env bash
# update-check.sh [archive]: installs the real 0.1.6, gives it a job, and updates
# it with this folder's install script: to <archive>, or without one to the newest
# release. Regent must then be the new version, start, and still know the job.
set -euo pipefail
[ "${CI:-}" = true ] || { echo "This replaces the Regent of the computer it runs on: CI only." >&2; exit 1; }
root="$(cd "$(dirname "$0")/../.." && pwd)"
archive="${1:-}" old=0.1.6 repo=Regent33/Regent exe="" script=install.sh
export REGENT_NO_LAUNCH=1 REGENT_NO_FFMPEG=1
case "$(uname -s)" in
  Darwin) name=regent-macos-aarch64.tar.gz ;;
  Linux) name=regent-linux-x86_64.tar.gz ;;
  *) name=regent-windows-x86_64.zip exe=.exe script=install.ps1 ;;
esac

# install <script> [archive], the way the install line runs it
install() {
  if [ -n "$exe" ]; then
    REGENT_LOCAL_ARCHIVE="${2:+$(cygpath -w "$2")}" SCRIPT="$(cygpath -w "$1")" \
      powershell -NoProfile -ExecutionPolicy Bypass -Command 'iex (Get-Content -Raw -LiteralPath $env:SCRIPT)'
  else
    REGENT_LOCAL_ARCHIVE="${2:-}" sh < "$1"
  fi
}
regent() { "$HOME/.regent/bin/regent-cli$exe" "$@"; }
is() { [ "$(regent version | tr -d '\r')" = "regent $1" ] || { echo "::error::not $1 but $(regent version)"; exit 1; }; }

work="$(mktemp -d)"
curl -fsSL "https://raw.githubusercontent.com/$repo/v$old/scripts/$script" -o "$work/$script"
curl -fsSL "https://github.com/$repo/releases/download/v$old/$name" -o "$work/$name"
install "$work/$script" "$work/$name"
is "$old"
regent cron add standup --schedule "daily 08:00" --prompt "say good morning"

if [ -n "$archive" ]; then
  want="$(sed -n 's/^  "version": "\(.*\)",$/\1/p' "$root/src/regent-cli/package.json")"
else
  want="$(curl -fsSLI -o /dev/null -w '%{url_effective}' "https://github.com/$repo/releases/latest" | sed 's|.*/v||')"
fi
echo "--- now $want"
install "$root/scripts/$script" "$archive"
is "$want"
regent cron list | grep standup || { echo "::error::the job is gone"; exit 1; }
echo "0.1.6 became $want, and the job is still there"
