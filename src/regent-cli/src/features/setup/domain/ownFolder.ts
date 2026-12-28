// The folder Regent keeps his things in is his alone: `uninstall --purge` deletes
// it whole, so it must never be one that already holds somebody's files.
import { existsSync, mkdirSync, readdirSync, rmdirSync, writeFileSync } from "node:fs";
import { homedir } from "node:os";
import { dirname, join, resolve } from "node:path";

/** In a folder setup gave him. The uninstaller deletes no other chosen one. */
export const OWN = ".regent-home";

function inside(dir: string): string[] {
  try {
    return readdirSync(dir);
  } catch {
    return []; // not made yet
  }
}

/** What was typed, as a whole path: it is remembered, and read from anywhere. */
export function typedFolder(typed: string, usual: string): string {
  const path = typed.trim().replace(/^~(?=[\\/]|$)/, homedir());
  return path === "" ? usual : resolve(path);
}

/** Why `dir` can't be used, if it can't. It is made to find out; what was made
 * goes away again, since nothing is decided yet. */
export function whyNot(dir: string): string | undefined {
  const missing: string[] = [];
  let at = resolve(dir);
  for (; !existsSync(at) && dirname(at) !== at; at = dirname(at)) missing.push(at);
  try {
    mkdirSync(dir, { recursive: true });
  } catch {
    return `This folder can't be made: ${dir}`;
  }
  for (const made of missing) rmdirSync(made); // removes an empty folder only
  return undefined;
}

/** The folder to use for `picked`: itself, or one of his own in it. */
export function ownFolder(picked: string, usual: string): string {
  const names = inside(picked);
  const his = names.includes(OWN) || names.includes("state.db");
  if (picked === usual || names.length === 0 || his) return picked;
  return ownFolder(join(picked, "Regent"), usual);
}

/** Marks a made folder as his. One he already lived in may hold more: unmarked. */
export function markOwn(home: string): void {
  if (inside(home).length === 0) {
    writeFileSync(
      join(home, OWN),
      "Regent's own folder. Removing Regent with --purge deletes it.\n",
    );
  }
}
