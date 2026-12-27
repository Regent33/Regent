// What stopped the terminal app, kept for `regent logs --cli` and the App's
// Settings, Logs. It only stood on the screen before.
import { appendFileSync, mkdirSync } from "node:fs";
import { join } from "node:path";

/** What looks like a key never gets to the disk. */
const KEYS = /\b(sk|pk|rk|ghp|gho|xox[a-z]|AIza|hf)[-_][-_A-Za-z0-9]{8,}|\bAIza[-_A-Za-z0-9]{20,}/g;

export function crashLine(error: unknown, now = new Date()): string {
  const stack = error instanceof Error ? (error.stack ?? error.message) : String(error);
  const lines = stack.split("\n").slice(0, 6);
  const text = lines.map((line) => line.trim()).join(" | ");
  return `${now.toISOString()} ERROR regent::cli: ${text.replace(KEYS, "[hidden]")}\n`;
}

export function keepCrash(home: string, error: unknown): void {
  try {
    mkdirSync(join(home, "logs"), { recursive: true });
    appendFileSync(join(home, "logs", "cli.log"), crashLine(error));
  } catch {
    // It still stands on the screen.
  }
}
