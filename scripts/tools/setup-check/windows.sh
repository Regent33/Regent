#!/bin/bash
# Regent Setup on a new Windows, clicked through as a person would.
#   windows.sh <Regent Setup_…-setup.exe> <folder for the pictures>
set -u
setup=$1 out=$2 exe=.exe
. "$(dirname "$0")/common.sh"
ps() { timeout 180 powershell -NoProfile -Command "$@" </dev/null; }
local_app=$(cygpath -u "$LOCALAPPDATA") dir="$(cygpath -u "$LOCALAPPDATA")/Programs/Regent"
screens() { bun "$here/screens.ts" 9222 "$@"; }
pic() { cygpath -m "$out/$1.png"; }

# GitHub's computers carry Microsoft's C++ libraries, a new Windows doesn't.
# Those named _clr0400 are Windows' own: without them no PowerShell starts.
ps 'Get-ChildItem C:\Windows\System32 -Include msvcp140*.dll,vcruntime140*.dll -Exclude *_clr0400* -Recurse -Depth 0 | % { takeown /f $_.FullName | Out-Null; icacls $_.FullName /grant "*S-1-5-32-544:F" | Out-Null; Rename-Item $_.FullName ($_.Name + ".away") }; (Get-ChildItem C:\Windows\System32\*.dll.away).Count' | sed 's/^/C++ libraries put away: /'
says "this computer still works without them" "^5" ps '$PSVersionTable.PSVersion.Major'
# Setup and the App let themselves be looked into. Explorer starts the App, so it has to know too.
ps '[Environment]::SetEnvironmentVariable("WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS","--remote-debugging-port=9222","User")'
export WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS=--remote-debugging-port=9222

install() { # name for the pictures, what the first button says
  # Git Bash would hand over /S as S:/, and Setup would wait for a click.
  MSYS_NO_PATHCONV=1 timeout 180 "$setup" /S || no "$1: Setup did not unpack itself in three minutes"; local start; start=$(find "$local_app" -maxdepth 3 -iname 'regent-installer.exe' | head -1)
  [ -n "$start" ] || { no "$1: Setup unpacked itself nowhere"; return 1; }
  "$start" & sleep 3
  screens wait "Built to serve" 60 shot "$(pic "$1-1-welcome")" click "$2" wait "Free and open source" shot "$(pic "$1-2-license")" \
    click Continue wait "Where should Regent go" shot "$(pic "$1-3-folder")" click Install \
    wait "is ready" 240 shot "$(pic "$1-4-ready")" && ok "$1: Setup goes through" || no "$1: Setup stopped on the way"
}
remove() { # name
  "$dir/uninstall.exe" & sleep 3
  screens wait "Remove Regent?" 60 shot "$(pic "$1-1-confirm")" click "Remove Regent" wait "is removed" 120 shot "$(pic "$1-2-removed")" click Close \
    && ok "$1: removing goes through" || no "$1: removing stopped on the way"
  sleep 8; gone "$1: the program folder" "$dir"
  says "$1: no Regent runs any more" "^0" ps '(Get-Process regent*,Regent -EA 0).Count'
  says "$1: PATH doesn't name it" "^False" ps '[string]([Environment]::GetEnvironmentVariable("Path","User") -like "*Programs\Regent*")'
  says "$1: not under Installed apps" "^False" ps 'Test-Path HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\Regent'
}

# 1. A computer that never had Regent.
install new "Set up Regent"
screens click "Open Regent"; sleep 12
screens shot "$(pic new-5-app)" say > "$out/new-app-says.txt" && ok "new: the App opens" || no "new: the App doesn't open"
ps 'Stop-Process -Name Regent,regent-desktop -Force -EA 0'; sleep 3
pretend; works "$dir/bin" new
says "new: a new terminal knows regent" "0.2.0" ps '$env:Path=[Environment]::GetEnvironmentVariable("Path","Machine")+";"+[Environment]::GetEnvironmentVariable("Path","User"); regent --version'
says "new: Regent is in the Start menu" "^True" ps 'Test-Path "$env:APPDATA\Microsoft\Windows\Start Menu\Programs\Regent.lnk"'
remove new; [ -s "$HOME/.regent/config.yaml" ] && ok "new: what he knows stays" || no "new: ~/.regent is gone too"

# 2. Over the version people have today.
rm -rf "$HOME/.regent"; pretend
REGENT_NO_LAUNCH=1 REGENT_NO_FFMPEG=1 ps 'irm https://raw.githubusercontent.com/Regent33/Regent/v0.1.6/scripts/install.ps1 | iex' | tail -3
says "old: 0.1.6 answers" "bread\|flour" "$HOME/.regent/bin/regent-cli.exe" ask "How do I bake my first loaf of bread?"
before=$(sha256sum < "$HOME/.regent/config.yaml")
install over "Set up Regent"; ps 'Stop-Process -Name regent-installer -Force -EA 0'
[ "$before" = "$(sha256sum < "$HOME/.regent/config.yaml")" ] && ok "over: the settings are as they were" || no "over: the settings changed"
works "$dir/bin" over
says "over: the old chat is there" "bread\|loaf" "$dir/bin/regent-cli.exe" sessions list
says "over: a new terminal gets the new one" "0.2.0" ps '$env:Path=[Environment]::GetEnvironmentVariable("Path","Machine")+";"+[Environment]::GetEnvironmentVariable("Path","User"); regent --version'

# 3. A file is missing: Setup once more.
rm -f "$dir/bin/regent-deacon.exe"
install repair "Set up Regent"; ps 'Stop-Process -Name regent-installer -Force -EA 0'
works "$dir/bin" repair
remove last
finish
