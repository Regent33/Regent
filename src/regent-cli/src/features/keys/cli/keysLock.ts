// `regent keys lock | unlock`: the engine rewrites the key file, this says what
// happened. Names only, never a value.
import { readdirSync } from "node:fs";
import { out, printError } from "@app/cli/runtime.ts";
import { askEngine, hasLockedKeys } from "@shared/infrastructure/storage/keyLock.ts";
import { style } from "@shared/ui/style.ts";

const names = (value: unknown): string[] =>
  Array.isArray(value) ? value.filter((n): n is string => typeof n === "string") : [];

/** Other copies of the key file (`.env.bak`), which a lock doesn't touch. */
export function otherCopies(home: string): string[] {
  try {
    return readdirSync(home).filter((f) => f.includes(".env") && f !== ".env" && f !== ".env.lock");
  } catch {
    return [];
  }
}

// What a lock asks of the owner later. The engine refuses where it can't lock.
const KEEP_SAFE = {
  win32: [
    "  It does not stop a program that already runs as your Windows user.",
    "  Keep your keys somewhere safe: on a new PC, after a new Windows or a reset",
    "  Windows password you may have to enter them again.",
  ],
  darwin: [
    "  It does not stop a program that already runs as you. macOS may ask whether",
    "  Regent's programs may use the Keychain: choose Always Allow.",
    "  Keep your keys somewhere safe: on another Mac, or after a Keychain reset, you",
    "  have to enter them again.",
  ],
  linux: [
    "  It does not stop a program that already runs as you. Regent can only read them",
    "  while your desktop's keyring is unlocked, so not over SSH or before you log in.",
    "  Keep your keys somewhere safe: on another PC, or after a keyring reset, you have",
    "  to enter them again.",
  ],
};

export function lockKeys(
  home: string,
  ask = askEngine,
  platform: string = process.platform,
): number {
  let answer: Record<string, unknown>;
  try {
    answer = ask(home, ["lock"]);
  } catch (error) {
    printError(`the keys were not locked and the file is as it was: ${(error as Error).message}`);
    return 1;
  }
  const keys = names(answer.keys);
  if (keys.length === 0) {
    out(style.grey("there is no key to lock yet. Save one, then run this again."));
    return 0;
  }
  out(`${style.pass("✓")} ${keys.length} locked: ${keys.join(", ")}`);
  const settings = names(answer.settings);
  if (settings.length > 0) out(style.grey(`  settings stay readable: ${settings.join(", ")}`));
  const commented = names(answer.commented);
  if (commented.length > 0) {
    out(
      `  ⚠ comments were left as they are, and these seem to hold a key: ${commented.join(", ")}`,
    );
  }
  const copies = otherCopies(home);
  if (copies.length > 0) {
    out(`  ⚠ other copies of the key file were left as they are: ${copies.join(", ")}`);
  }
  out(style.grey("  A copy of the file is of no use to another person or on another PC."));
  const system = platform === "win32" || platform === "darwin" ? platform : "linux";
  for (const line of KEEP_SAFE[system]) out(style.grey(line));
  out(
    style.grey("  If a provider refuses its key now, an older Regent is still open: restart it."),
  );
  return 0;
}

export function unlockKeys(home: string, ask = askEngine): number {
  try {
    const keys = names(ask(home, ["unlock"]).keys);
    out(
      keys.length === 0
        ? style.grey("the keys were not locked.")
        : `${style.pass("✓")} ${keys.length} unlocked, saved as plain text again: ${keys.join(", ")}`,
    );
    return 0;
  } catch (error) {
    printError(`the keys were not unlocked and the file is as it was: ${(error as Error).message}`);
    return 1;
  }
}

/** The line `regent keys list` ends with. */
export function lockState(lines: readonly string[]): string {
  return hasLockedKeys(lines)
    ? "keys are locked: only your own user on this computer opens them (undo: regent keys unlock)"
    : "keys are saved as plain text (you can lock them: regent keys lock)";
}
