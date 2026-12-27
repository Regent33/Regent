// Locked values in `.env` (`regent keys lock`). The CLI never opens one: it asks
// the engine to lock, unlock or prepare a value for saving, as its config
// commands do, and hands locked values on to the programs it starts, which open
// them themselves (`key_lock.rs`).
import { dirname } from "node:path";
import { deaconCandidates } from "@shared/infrastructure/deacon/locate.ts";

// `v1`: locked by Windows. `k1`: by the master key in the key store of macOS or
// Linux, which opens a value only under the name it was saved with.
export const isLocked = (value: string): boolean => /^\s*"*enc:[vk]1:/.test(value);

/** Whether any key in the file is locked. */
export const hasLockedKeys = (lines: readonly string[]): boolean =>
  lines.some((line) => !line.trimStart().startsWith("#") && /=\s*"*enc:[vk]1:/.test(line));

/**
 * `regent-deacon config keys …`; its answer, or a throw saying why not. An
 * engine from before key locking answers nothing here and changes nothing, so
 * the next candidate is tried.
 */
export function askEngine(
  home: string,
  args: readonly string[],
  input = "",
): Record<string, unknown> {
  let why = "Regent's engine was not found";
  for (const exe of deaconCandidates()) {
    const r = Bun.spawnSync([exe, "config", "keys", ...args], {
      env: { ...process.env, REGENT_HOME: home },
      stdin: new TextEncoder().encode(input),
      // macOS and Linux may ask the owner for a password first: stopping the engine
      // then would leave the file's lock behind.
      ...(process.platform === "win32" ? { timeout: 30_000 } : {}),
      windowsHide: true,
    });
    let answer: Record<string, unknown>;
    try {
      answer = JSON.parse(r.stdout.toString()) as Record<string, unknown>;
    } catch {
      // Not its output: that could hold the value it was given.
      why = "this version of Regent's engine can't lock keys; update Regent";
      continue;
    }
    if (answer.status === "ok") return answer;
    throw new Error(typeof answer.detail === "string" ? answer.detail : "the engine refused");
  }
  throw new Error(why);
}

/** Why the locked `value` of `key` can't be used on this computer; nothing when it can. */
export function whyLocked(
  home: string,
  key: string,
  value: string,
  ask = askEngine,
): string | undefined {
  try {
    ask(home, ["check", key], value);
    return undefined;
  } catch (error) {
    return (error as Error).message;
  }
}

/** What to write for `key`: in a locked file the engine locks a new key first. */
export function valueToSave(
  path: string,
  lines: readonly string[],
  key: string,
  value: string,
  ask = askEngine,
): string {
  if (!hasLockedKeys(lines) || value === "") return value;
  const { value: sealed } = ask(dirname(path), ["seal", key], value);
  if (sealed === null) return value; // a setting, not a key
  if (typeof sealed === "string" && isLocked(sealed)) return sealed;
  throw new Error(`${key} was not saved: the engine did not lock it`);
}
