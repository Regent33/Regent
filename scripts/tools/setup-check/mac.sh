#!/bin/bash
# Regent.app out of its .dmg on a new Mac, as a person would: drag it to
# Applications, open it, talk to it, throw it away.
#   mac.sh <Regent_….dmg> <folder for the pictures>
set -u
dmg=$1 out=$2 exe=
. "$(dirname "$0")/common.sh"
app=/Applications/Regent.app
pic() { sleep "${2:-2}"; screencapture -x "$out/$1.png"; }

hdiutil attach "$dmg" -mountpoint /tmp/regent-dmg >/dev/null && ok "the .dmg opens" || no "the .dmg doesn't open"
open /tmp/regent-dmg; pic 1-dmg 5; cp -R /tmp/regent-dmg/Regent.app /Applications/ && ok "it goes to Applications" || no "it can't be copied"
hdiutil detach /tmp/regent-dmg -force >/dev/null
ls -la "$app/Contents/MacOS" | tee "$out/inside.txt"
check "every signature inside holds" codesign --verify --deep --strict "$app"
for word in NSMicrophoneUsageDescription NSCameraUsageDescription; do check "it may ask: $word" plutil -extract $word raw "$app/Contents/Info.plist"; done
# macOS marks what a browser downloads. Without a paid Apple ID this is expected to say no.
xattr -w com.apple.quarantine "0081;00000000;Safari;" "$app"; spctl --assess --verbose "$app" 2>&1 | tee "$out/gatekeeper.txt"; xattr -dr com.apple.quarantine "$app"

open "$app" && sleep 25; pgrep -x regent-desktop >/dev/null || pgrep -f "$app/Contents/MacOS" >/dev/null && ok "the App opens" || no "the App doesn't open"
pic 2-first-start; says "the App found the engine inside itself" "$app/Contents/MacOS/regent-deacon" ps -axo command
osascript -e 'tell application "Regent" to quit'; sleep 5; pkill -f "$app"; sleep 2
pretend; works "$app/Contents/MacOS" mac
open "$app"; sleep 25; pic 3-with-a-model; says "its voice part runs from inside" "$app/Contents/MacOS/regent-voice-server" ps -axo command
osascript -e 'tell application "Regent" to quit'
# The engine first writes down what it learned, so it gets half a minute.
left() { ps -axo command | grep "$app" | grep -v grep; }
for i in $(seq 30); do left >/dev/null || break; sleep 1; done
# What it still does, thread by thread.
for id in $(pgrep -f "$app"); do sample "$id" 2 -file "$out/left-$id.txt" >/dev/null 2>&1; ps -o pid,ppid,etime,command -p "$id" >> "$out/left.txt"; done
echo "gone after $i seconds"; [ -z "$(left)" ] && ok "closing it leaves nothing behind" || no "closing it leaves this behind: $(left | cut -c1-120 | tr '\n' ' ')"
cp "$HOME"/.regent/logs/* "$out/" 2>/dev/null
rm -rf "$app"; [ -s "$HOME/.regent/config.yaml" ] && ok "thrown away, and what he knows stays" || no "~/.regent is gone too"

# The terminal alone, as published today.
curl -fsSL https://raw.githubusercontent.com/Regent33/Regent/v0.1.6/scripts/install.sh | REGENT_NO_LAUNCH=1 sh 2>&1 | tail -3
says "one line in the terminal: 0.1.6 answers" "Orion" "$HOME/.regent/bin/regent-cli" ask "What can I see in the sky tonight?"
finish
