# What windows.sh and linux.sh share. Only for a computer of GitHub's: it
# replaces ~/.regent.
[ -n "${CI:-}" ] || { echo "only on a computer of GitHub's: this replaces ~/.regent" >&2; exit 2; }
here=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd); bad=0
version=$(grep -m1 '"version"' "$(git rev-parse --show-toplevel)/src/regent-app/Installer/src-tauri/tauri.conf.json" | cut -d'"' -f4)
mkdir -p "$out"; bun "$here/../mac-pictures/model.ts" 5315 & model=$!
trap 'kill $model 2>/dev/null' EXIT

ok() { echo "ok    $*" | tee -a "$out/results.txt"; }
no() { echo "BAD   $*" | tee -a "$out/results.txt"; echo "::error::$*"; bad=1; }
# words, then a command that has to work
check() { local what=$1 said; shift; if said=$("$@" 2>&1); then ok "$what"; else no "$what: $(echo "$said" | tail -4 | tr '\n' ' ')"; fi; }
# words, what has to be said, then a command
says() { local what=$1 want=$2 said; shift 2; said=$("$@" 2>&1); if echo "$said" | grep -q -- "$want"; then ok "$what"; else no "$what: $(echo "$said" | tail -4 | tr '\n' ' ' | cut -c1-300)"; fi; }
gone() { if [ -e "$2" ]; then no "$1 is still there: $(ls -A "$2" | head -8 | tr '\n' ' ')"; else ok "$1 is gone"; fi; }

pretend() { # a home that knows the pretend model
  mkdir -p "$HOME/.regent"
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
}
# bin folder: the terminal, the engine, the voice and the chats there
works() {
  says "$2: says its version" "$version" "$1/regent-cli$exe" --version
  says "$2: answers a question" "Orion" "$1/regent-cli$exe" ask "What can I see in the sky tonight?"
  # The braces: without them the number was that of the shell around it, the
  # server lived on, and its engine looked like one the App had left behind.
  (cd "$1" && { REGENT_VOICE_PORT=8123 REGENT_VOICE_AUTODOWNLOAD=0 ./regent-voice-server$exe > "$out/voice-$2.txt" 2>&1 & echo $! > "$out/voice.pid"; }); sleep 6
  says "$2: the voice part starts" "{" curl -s -m 5 http://127.0.0.1:8123/health
  kill "$(cat "$out/voice.pid")" 2>/dev/null; rm -f "$out/voice.pid"
}
finish() { echo; cat "$out/results.txt"; exit $bad; }
