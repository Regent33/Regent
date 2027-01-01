#!/bin/bash
# Regent Setup on a new Linux, clicked through with a mouse on a screen of its own.
#   linux.sh <Regent Setup_….AppImage> <folder for the pictures>
# WebKitGTK can't be looked into from outside, so the places of the buttons were
# read off the preview (screens.ts … size 880x620 where "Install"), and files
# tell whether a click did something. The pictures are for the eye.
set -u
setup=$1 out=$2 exe=
. "$(dirname "$0")/common.sh"
dir="$HOME/.local/share/Regent"
export DISPLAY=:77 GDK_BACKEND=x11 LIBGL_ALWAYS_SOFTWARE=1 PATH="$HOME/.local/bin:$PATH"
Xvfb :77 -screen 0 1280x860x24 >/dev/null 2>&1 & sleep 2; openbox >/dev/null 2>&1 & sleep 1
# A desktop tells its services which screen there is. Without that they never
# start, and every GTK program waits 25 seconds for them.
dbus-update-activation-environment --systemd DISPLAY 2>/dev/null
chmod +x "$setup"
pic() { sleep "${2:-2}"; import -window root "$out/$1.png"; }
window() { for _ in $(seq 60); do w=$(xdotool search --onlyvisible --name "^$1$" 2>/dev/null | tail -1); [ -n "$w" ] && return; sleep 1; done; no "no window called $1"; return 1; }
click() { xdotool mousemove --window "$w" "$1" "$2"; sleep 0.4; xdotool click 1; sleep 2; }
drawn() { [ "$(identify -format %k "$1")" -gt 9 ]; } # more colours than an empty screen
looks() { for w in $(xdotool search --onlyvisible --name .); do xdotool getwindowname "$w"; xdotool getwindowgeometry "$w"; done; ps -eo pid,etimes,args | grep -i "webkit\|regent" | cut -c1-200; }
until_there() { for _ in $(seq "$2"); do [ -e "$1" ] && return 0; sleep 1; done; return 1; }

install() { # name, where the first button is
  "$setup" --appimage-extract-and-run >"$out/$1-setup.txt" 2>&1 & window "Regent Setup" || return 1
  pic "$1-1-welcome" 5; click $2; pic "$1-2-license"; click 783 569; pic "$1-3-folder"; click 795 569
  until_there "$dir/app/Regent" 120 && until_there "$HOME/.local/share/applications/regent.desktop" 30 && ok "$1: Setup goes through" || no "$1: Setup put no app there"
  pic "$1-4-ready" 4
}
close() { pkill -f regent-installer; sleep 2; }

# 1. A computer that never had Regent.
install new "124 457"
click 145 386; sleep 14; window Regent && ok "new: the App opens" || no "new: the App doesn't open"; pic new-5-app 6
drawn "$out/new-5-app.png" && ok "new: the App draws its page" || { pic new-5-app 40; drawn "$out/new-5-app.png" && no "new: the App takes a minute to draw" || no "new: the App stays black"; looks > "$out/new-5-app.txt" 2>&1; }
says "new: Setup is closed" "^$" pgrep -f regent-installer
pkill -x Regent; close; pretend; works "$dir/bin" new
says "new: a new terminal knows regent" "$version" bash -lc "regent --version"
check "new: the entry in the menu is right" desktop-file-validate "$HOME/.local/share/applications/regent.desktop"

# 2. Removing it, from the same file.
"$setup" --appimage-extract-and-run >/dev/null 2>&1 & window "Regent Setup"; pic gone-1-welcome 5
click 101 499; pic gone-2-confirm; click 763 569; sleep 8; pic gone-3-removed; close
[ -e "$dir" ] && { no "removing from the window left $dir"; sh "$dir/uninstall.sh" | tail -2; } || ok "removing from the window goes through"
gone "the entry in the menu" "$HOME/.local/share/applications/regent.desktop"; gone "the regent command" "$HOME/.local/bin/regent"
says "no Regent runs any more" "^$" pgrep -l regent
[ -s "$HOME/.regent/config.yaml" ] && ok "what he knows stays" || no "~/.regent is gone too"

# 3. Over the version people have today.
rm -rf "$HOME/.regent"; pretend
curl -fsSL https://raw.githubusercontent.com/Regent33/Regent/v0.1.6/scripts/install.sh | REGENT_NO_LAUNCH=1 sh 2>&1 | tail -3
says "old: 0.1.6 answers" "bread\|flour" "$HOME/.regent/bin/regent-cli" ask "How do I bake my first loaf of bread?"
before=$(sha256sum < "$HOME/.regent/config.yaml")
install over "124 457"; close
[ "$before" = "$(sha256sum < "$HOME/.regent/config.yaml")" ] && ok "over: the settings are as they were" || no "over: the settings changed"
works "$dir/bin" over
says "over: the old chat is there" "bread\|loaf" "$dir/bin/regent-cli" sessions list
says "over: a new terminal gets the new one" "$version" bash -lc "regent --version"

# 4. A file is missing: Setup once more.
rm -f "$dir/bin/regent-deacon" "$dir/app/Regent"; install repair "124 457"; close; works "$dir/bin" repair
check "the script that removes it" sh "$dir/uninstall.sh"; gone "the program folder" "$dir"
finish
