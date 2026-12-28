// Chat paths on this machine: resolve one (`~`, the chat's folder for
// relative ones), stat it, and say whether it may open. The terminal links
// only what this finds; `regent open` acts only on what this finds.
import { realpathSync, statSync } from "node:fs";
import { homedir } from "node:os";
import { dirname, isAbsolute, join, resolve } from "node:path";
import { fileUrl, hyperlinksSupported, osc8 } from "@features/files/domain/hyperlink.ts";
import { findPaths } from "@features/files/domain/pathDetect.ts";
import { type Opening, opening } from "@features/files/domain/pathSafety.ts";

export interface LocalPath {
  readonly path: string;
  readonly dir: boolean;
  readonly opening: Opening;
}

const WINDOWS = process.platform === "win32";

/** An absolute local path, or undefined. Network paths are refused before any
 * stat: touching `\\host\share` would authenticate to that host. */
export function resolveLocal(raw: string, cwd: string, home: string): string | undefined {
  const p = raw.trim();
  if (p === "" || p.length > 1024 || /^(?:\\\\|\/\/)/.test(p) || [...p].some((c) => c < " ")) {
    return undefined;
  }
  if (/^~[\\/]/.test(p)) return join(home, p.slice(2));
  if (WINDOWS ? /^[A-Za-z]:[\\/]/.test(p) : p.startsWith("/")) return resolve(p);
  if (isAbsolute(p) || /^[A-Za-z]:/.test(p)) return undefined; // `\x`, `C:x`: drive-relative
  return resolve(cwd, p);
}

/** What `raw` is on disk, or null when it is not a file or folder here. */
export function inspectLocal(
  raw: string,
  cwd = process.cwd(),
  home = homedir(),
  env: NodeJS.ProcessEnv = process.env,
): LocalPath | null {
  const path = resolveLocal(raw, cwd, home);
  if (path === undefined) return null;
  const stat = statSync(path, { throwIfNoEntry: false });
  if (stat === undefined || !(stat.isFile() || stat.isDirectory())) return null;
  let real = path;
  try {
    real = realpathSync.native(path);
  } catch {
    // keep the spelled path
  }
  const facts = {
    dir: stat.isDirectory(),
    executableBit: !WINDOWS && stat.isFile() && (stat.mode & 0o111) !== 0,
    ...(env.PATHEXT === undefined ? {} : { pathext: env.PATHEXT }),
    ...(env.REGENT_HOME === undefined ? {} : { regentHome: env.REGENT_HOME }),
  };
  // The link's own spelling and its target must both be safe (a `.pdf` link
  // to an `.exe` stays a program).
  const kinds = [opening(path, facts), opening(real, facts)];
  const worst = kinds.find((k) => k !== "open") ?? "open";
  return { path, dir: facts.dir, opening: worst };
}

const cache = new Map<string, { readonly hit: LocalPath | null; readonly at: number }>();
const MISS_TTL_MS = 4000;

/** `inspectLocal`, cached: a streaming reply re-renders on every token. */
function lookup(raw: string): LocalPath | null {
  const known = cache.get(raw);
  if (known !== undefined && (known.hit !== null || Date.now() - known.at < MISS_TTL_MS)) {
    return known.hit;
  }
  if (cache.size > 2000) cache.clear(); // ponytail: wholesale, an LRU if it ever matters
  const hit = inspectLocal(raw);
  cache.set(raw, { hit, at: Date.now() });
  return hit;
}

/** Where a terminal link points: the file, or for a program or a sealed file
 * the folder holding it, so a Ctrl+click never runs or exposes anything. */
export function linkTarget(found: LocalPath): string {
  const safe = found.opening === "open" || found.opening === "folder";
  return fileUrl(safe ? found.path : dirname(found.path));
}

const HYPERLINKS = hyperlinksSupported(process.env, process.stdout.isTTY === true);

/** `text` with its existing paths as OSC 8 links, or unchanged where the
 * terminal can't show them. */
export function linkPaths(
  text: string,
  codeSpan = false,
  enabled = HYPERLINKS,
  find: (raw: string) => LocalPath | null = lookup,
): string {
  if (!enabled) return text;
  let out = "";
  let last = 0;
  for (const m of findPaths(text, { codeSpan })) {
    const found = find(m.path);
    out += text.slice(last, m.start) + (found === null ? m.path : osc8(linkTarget(found), m.path));
    last = m.end;
  }
  return out + text.slice(last);
}
