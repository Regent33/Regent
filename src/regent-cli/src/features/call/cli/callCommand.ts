// `regent call`: talk to Regent from a browser tab. Starts the local voice
// server if it isn't running (and leaves it running, so the next call is
// quick), then prints the link to the server's own call page. Butler in the App
// is the fuller version of the same call. Other settings live in `regent voice`.
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { EXIT } from "@app/cli/exit.ts";
import { out, printError } from "@app/cli/runtime.ts";
import { NO_VOICE_SERVER } from "@features/voice/cli/voiceBackend.ts";
import {
  speechServerState,
  speechServerUp,
  speechServerWarm,
  startSpeechServerDetached,
  stopStaleRustServer,
} from "@features/voice/cli/voiceServe.ts";
import { regentHome } from "@shared/infrastructure/deacon/locate.ts";
import { style } from "@shared/ui/style.ts";

const CALL_PAGE = "http://localhost:8000/call";
const delay = (ms: number): Promise<void> => new Promise((r) => setTimeout(r, ms));

export function callCommand(profile: string, args: string[]): number | Promise<number> {
  switch (args[0]) {
    case undefined:
      return startCall(profile);
    // Remove after one release: it opened the separate web page (src/regent-web).
    case "serve":
      printError("`regent call serve` is gone: its separate web page was retired.");
      out(style.grey("  Use `regent call` instead, or Butler in the Regent App."));
      return EXIT.usage;
    default:
      printError("usage: regent call");
      out(style.grey("  starts the local voice server and prints your call link."));
      return EXIT.usage;
  }
}

async function startCall(profile: string): Promise<number> {
  // The link carries the call's key, so it goes to a person's terminal only:
  // never a pipe or a log, and never another program's command line (which is
  // why this doesn't open the browser itself). The server follows the same rule.
  if (process.stdout.isTTY !== true && process.env.REGENT_FORCE_TTY !== "1") {
    printError("`regent call` prints a private link, so it needs a terminal.");
    out(style.grey("  Run it in your shell, or use Butler in the Regent App."));
    return EXIT.usage;
  }
  if (!(await ensureSpeechBackend(profile))) return EXIT.failure;
  const token = callToken(profile);
  if (!token) {
    printError("the running voice server belongs to a separate Regent, or has no call key.");
    out(style.grey("  Stop it, then run `regent call` again."));
    return EXIT.failure;
  }
  out(`${style.pass("✓")} open this in your browser to talk:`);
  out(`  ${style.teal(`${CALL_PAGE}#token=${token}`)}`);
  return EXIT.ok;
}

function callToken(profile: string): string {
  try {
    return readFileSync(join(regentHome(profile), "voice-call.token"), "utf8").trim();
  } catch {
    return "";
  }
}

// Bring up the speech server if it isn't already on :8000, then wait for its
// models to WARM: the cold first turn (15-25s) is what makes the call feel slow.
async function ensureSpeechBackend(profile: string): Promise<boolean> {
  let state = await speechServerState();
  if (state === "stale") {
    out(`${style.teal("replacing an old voice server…")} ${style.grey("(:8000)")}`);
    stopStaleRustServer();
    await delay(300);
    state = "down";
  }
  if (state === "other") {
    printError("another program is using port 8000, where Regent's voice server runs.");
    out(style.grey("  Close it (an old Python voice server, for example), then try again."));
    return false;
  }
  if (state === "down") {
    if (!startSpeechServerDetached(profile)) {
      printError(NO_VOICE_SERVER);
      return false;
    }
    out(
      `${style.teal("starting the voice server…")} ${style.grey("whisper + Kokoro, on this computer")}`,
    );
    // 250ms ticks, 25s in all: ready is usually seen within one tick.
    for (let i = 0; i < 100 && !(await speechServerUp()); i++) await delay(250);
    if (!(await speechServerUp())) {
      printError("the voice server didn't start. Run `regent voice serve` to see why.");
      return false;
    }
  }

  if (!(await speechServerWarm())) {
    out(style.grey("  loading the speech models…"));
    for (let i = 0; i < 120 && !(await speechServerWarm()); i++) await delay(250);
  }
  if (!(await speechServerWarm()))
    out(style.grey("  still loading: the first turn may be slow, then it's fast."));
  return true;
}
