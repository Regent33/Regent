#!/bin/bash
# Pictures of Regent on a Mac: the App page by page, light and dark, and the
# terminal. For a Mac of GitHub's (mac-pictures.yml): it writes to ~/.regent and
# types on the screen, so don't run it on one with a Regent of your own.
#   pictures.sh <Regent.app> <folder for the pictures>
set -u
app=$1 out=$2
here=$(cd "$(dirname "$0")" && pwd) root=$(cd "$(dirname "$0")/../../.." && pwd)
[ -n "${CI:-}" ] || { echo "only on a Mac of GitHub's: this replaces ~/.regent" >&2; exit 2; }
mkdir -p "$out" "$HOME/.regent/bin"
cp "$root"/target/debug/regent-{deacon,gateway,voice-server} "$root/src/regent-cli/dist/regent-cli" "$HOME/.regent/bin/"
export PATH="$HOME/.regent/bin:$PATH" REGENT_DEACON_PATH="$HOME/.regent/bin/regent-deacon"
ln -sf "$HOME/.regent/bin/regent-cli" "$HOME/.regent/bin/regent"

bun "$here/model.ts" 5315 &
trap 'kill %1 2>/dev/null' EXIT
cat > "$HOME/.regent/config.yaml" <<'YAML'
providers:
  mine:
    kind: llamacpp
    base_url: http://127.0.0.1:5315/v1
    api_key_env: ''
    models: [quiet-one]
agents_defaults:
  primary: { provider: mine, model: quiet-one }
  auto_fallback: false
memory:
  embeddings: false
YAML
sleep 1
for question in "What can I see in the sky tonight?" "How do I bake my first loaf of bread?" "Plan three quiet days by a river"; do
  regent ask "$question" </dev/null >/dev/null || echo "::warning::no answer to: $question"
done
regent agents create cook -d "plans meals and shopping" </dev/null >/dev/null
regent kanban create "Compare three trains to the lake" --details "Cheapest one before 10" </dev/null >/dev/null
regent kanban create "Write the shopping list" --agent cook </dev/null >/dev/null

# GitHub's Mac has a small screen; Regent is made for a bigger one.
cat > "$out/bigger.swift" <<'SWIFT'
import CoreGraphics
let screen = CGMainDisplayID()
let modes = (CGDisplayCopyAllDisplayModes(screen, nil) as? [CGDisplayMode] ?? []).filter { $0.width <= 1920 }
print("sizes:", modes.map { "\($0.width)x\($0.height)" })
if let best = modes.max(by: { $0.width * $0.height < $1.width * $1.height }) {
  var change: CGDisplayConfigRef?
  CGBeginDisplayConfiguration(&change)
  CGConfigureDisplayWithDisplayMode(change, screen, best, nil)
  // For the session: a plain change ends with this program.
  print("chosen: \(best.width)x\(best.height), \(CGCompleteDisplayConfiguration(change, .forSession) == .success ? "set" : "refused")")
}
SWIFT
swiftc -o "$out/bigger" "$out/bigger.swift" && "$out/bigger"; sleep 3

# The window of a program, in a file, with its shadow. The whole screen when it can't be found.
cat > "$out/window.swift" <<'SWIFT'
import CoreGraphics
let all = CGWindowListCopyWindowInfo([.optionOnScreenOnly, .excludeDesktopElements], kCGNullWindowID) as! [[String: Any]]
var best = (0, 0.0)
for w in all where (w[kCGWindowOwnerName as String] as? String ?? "").lowercased().contains(CommandLine.arguments[1].lowercased()) {
  // Regent's own pointer lies over everything, as large as the screen and empty.
  if w[kCGWindowLayer as String] as? Int != 0 { continue }
  let b = w[kCGWindowBounds as String] as! [String: Double], size = b["Width"]! * b["Height"]!
  if size > best.1 { best = (w[kCGWindowNumber as String] as! Int, size) }
}
print(best.0)
SWIFT
swiftc -o "$out/window" "$out/window.swift"; rm "$out/window.swift"
shot() { # name program
  id=$("$out/window" "$2")
  if [ "$id" != 0 ]; then screencapture -x -l "$id" "$out/$1.png"; else screencapture -x "$out/$1.png"; echo "::warning::$1: no window of $2, so the whole screen"; fi
}
keys() { osascript -e "tell application \"System Events\" to $1" || echo "::warning::not typed: $1"; }
go() { # words that the search window finds, seconds to wait
  keys 'keystroke "k" using command down'; sleep 1
  keys "keystroke \"$1\""; sleep 1.5
  keys 'key code 36'; sleep "${2:-2.5}"
}
look() { keys "tell appearance preferences to set dark mode to $1"; sleep 2; }

look true
open "$app"; sleep 25
screencapture -x "$out/00-whole-screen.png"
shot 01-new-chat regent
go "quiet days" 4; shot 02-chat regent
go Create; shot 03-create regent
go Kanban; shot 04-kanban regent
go Agents; shot 05-agents regent
go Schedule; shot 06-schedule regent
go "Knowledge graph" 5; shot 07-knowledge-graph regent
go Appearance; shot 08-settings regent
keys 'key code 53'; sleep 1
look false
go "New chat"; shot 09-new-chat-light regent
go "quiet days" 4; shot 10-chat-light regent
go Voice; shot 11-settings-light regent
keys 'key code 53'

# The App first goes: it stayed in front, and the words meant for the terminal went to it.
pkill -f "$app/Contents/MacOS" ; sleep 2
printf '#!/bin/bash\nexport PATH="$HOME/.regent/bin:$PATH"; cd ~; printf "\\e[8;44;120t"; clear; regent\n' > "$out/regent.command"
chmod +x "$out/regent.command"; open -a Terminal "$out/regent.command"
sleep 14; shot 12-terminal terminal
keys 'keystroke "How do I bake my first loaf of bread?"'; sleep 1; keys 'key code 36'; sleep 7
shot 13-terminal-chat terminal
screencapture -x "$out/14-terminal-whole-screen.png"
rm -f "$out/window" "$out"/bigger* "$out/regent.command"
# What the App and the engine wrote down, all of it about the made-up home.
mkdir -p "$out/logs"; cp "$HOME"/.regent/logs/* "$out/logs/" 2>/dev/null
ls -la "$out"
