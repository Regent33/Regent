// `regent voice serve` — one button for the local voice server
// (regent-voice-server: whisper + Kokoro over ONNX, models auto-download on
// first run). Finding the binary and the brain env live in voiceBackend.ts.
import { spawnSync } from "node:child_process";
import { EXIT } from "@app/cli/exit.ts";
import { out, printError } from "@app/cli/runtime.ts";
import { style } from "@shared/ui/style.ts";
import { brainEnv, findRustServer, NO_VOICE_SERVER } from "./voiceBackend.ts";

export { type VoiceModelSelection, voiceModelSelection } from "./voiceBackend.ts";

// Must match the Rust voice server's `CALL_PROTOCOL`
// (src/crates/regent-voice-server/src/infra/http/pages.rs) and the Desktop
// constant (src/regent-app/Desktop/shared/infrastructure/voice/protocol.ts).
// Kept honest by scripts/tests/verify-versions.py in CI.
export const CALL_PROTOCOL = 14;

export function voiceServe(profile: string): number {
  const rust = findRustServer(profile);
  if (!rust) {
    printError(NO_VOICE_SERVER);
    return EXIT.failure;
  }
  out(
    `${style.pass("✓")} starting local speech server ${style.grey("(rust · onnx): Ctrl-C to stop")}`,
  );
  const run = spawnSync(rust.bin, [], {
    stdio: "inherit",
    cwd: rust.cwd,
    env: brainEnv(profile),
  });
  return run.status ?? 0;
}
