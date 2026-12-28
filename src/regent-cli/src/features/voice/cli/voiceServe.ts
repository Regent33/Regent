// `regent voice serve` — one button for the local voice server
// (regent-voice-server: whisper + Kokoro over ONNX, models auto-download on
// first run). Finding the binary and the brain env live in voiceBackend.ts.
import { spawn, spawnSync } from "node:child_process";
import { get } from "node:http";
import { EXIT } from "@app/cli/exit.ts";
import { out, printError } from "@app/cli/runtime.ts";
import { style } from "@shared/ui/style.ts";
import { brainEnv, findRustServer, NO_VOICE_SERVER, RUST_BIN } from "./voiceBackend.ts";

export { type VoiceModelSelection, voiceModelSelection } from "./voiceBackend.ts";

// Must match the Rust voice server's `CALL_PROTOCOL`
// (src/crates/regent-voice-server/src/infra/http/pages.rs) and the Desktop
// constant (src/regent-app/Desktop/shared/infrastructure/voice/protocol.ts).
// Kept honest by scripts/tests/verify-versions.py in CI.
export const CALL_PROTOCOL = 13;

interface SpeechHealth {
  engine?: string;
  call_protocol?: number;
  warm?: boolean;
}

/** `other`: a program that isn't Regent's voice server has the port. */
export type SpeechServerState = "current" | "stale" | "other" | "down";

export function classifySpeechHealth(health: SpeechHealth | null): SpeechServerState {
  if (health === null) return "down";
  if (!String(health.engine).startsWith("regent-voice-server")) return "other";
  return health.call_protocol === CALL_PROTOCOL ? "current" : "stale";
}

/** Health probe. Resolves the parsed body, or null if unreachable. */
function speechHealth(): Promise<SpeechHealth | null> {
  return new Promise((resolve) => {
    const req = get("http://localhost:8000/health", (res) => {
      let body = "";
      res.on("data", (c) => {
        body += c;
      });
      res.on("end", () => {
        try {
          resolve(JSON.parse(body));
        } catch {
          resolve((res.statusCode ?? 500) < 500 ? {} : null);
        }
      });
    });
    req.on("error", () => resolve(null));
    req.setTimeout(800, () => {
      req.destroy();
      resolve(null);
    });
  });
}

/** True if the local speech server answers on :8000. */
export async function speechServerUp(): Promise<boolean> {
  return (await speechServerState()) === "current";
}

/** Distinguish unreachable, compatible, an old call contract, and a stranger. */
export async function speechServerState(): Promise<SpeechServerState> {
  return classifySpeechHealth(await speechHealth());
}

/** True once the server reports its models are warm (first call won't cold-load). */
export async function speechServerWarm(): Promise<boolean> {
  return (await speechHealth())?.warm === true;
}

/** Start the voice server detached so it survives + is reused across calls.
 *  Returns false if its binary can't be found. */
export function startSpeechServerDetached(profile: string): boolean {
  const rust = findRustServer(profile);
  if (!rust) return false;
  const child = spawn(rust.bin, [], {
    cwd: rust.cwd,
    env: brainEnv(profile),
    detached: true,
    stdio: "ignore",
    // No console window on Windows — a visible one invites the user to close
    // it, which kills the voice mid-call.
    windowsHide: true,
  });
  child.unref();
  return true;
}

/** Stop only the known Rust voice process after its health contract proved it
 * stale. The caller waits briefly for port 8000 before starting the new one. */
export function stopStaleRustServer(): void {
  const [bin, args] =
    process.platform === "win32"
      ? (["taskkill", ["/F", "/IM", RUST_BIN]] as const)
      : // Linux keeps only 15 letters of a program's name, macOS 16.
        (["pkill", ["-x", "regent-voice-se.*"]] as const);
  spawnSync(bin, [...args], { stdio: "ignore", windowsHide: true });
}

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
