// `regent keys [list | set <NAME> --stdin | rm <NAME>]` — manage provider API
// keys in $REGENT_HOME/.env (search providers + platform tokens). `set` upserts
// (adds if missing, updates if present); `list` shows what's configured
// (masked). The AI-model key (REGENT_API_KEY) is managed by `regent setup` and
// is protected here. The deacon/gateway read .env at launch, so changes apply
// on the next chat / gateway start.

import { readFileSync } from "node:fs";
import { join } from "node:path";
import { hiddenLine } from "@app/cli/hiddenLine.ts";
import { out, printError } from "@app/cli/runtime.ts";
import type { KeyGroup, ManagedKey } from "@features/keys/domain/keyCatalog.ts";
import {
  isRemovableKey,
  isSettableKey,
  MANAGED_KEYS,
  MAX_KEY_SLOTS,
} from "@features/keys/domain/keyCatalog.ts";
import { regentHome } from "@shared/infrastructure/deacon/locate.ts";
import { readDotenvLines, updateDotenv } from "@shared/infrastructure/storage/dotenvFile.ts";
import { isLocked } from "@shared/infrastructure/storage/keyLock.ts";
import { style } from "@shared/ui/style.ts";
import { lockKeys, lockState, unlockKeys } from "./keysLock.ts";

// Never managed here — the AI-model key is set via `regent setup`.
const PROTECTED = new Set(["REGENT_API_KEY"]);

const envPath = (home: string): string => join(home, ".env");

function readLines(home: string): string[] {
  return readDotenvLines(envPath(home));
}

// `KEY =value` is a live assignment: the deacon's loader splits on the first
// `=` and then trims the name, and `updateDotenv`'s own `envName` trims too --
// which is why `keys remove` deletes such a line. Only this lookup demanded
// that `=` touch the key, so `keys list` reported "not set" for a credential
// that was loaded and authenticating, and the Desktop page (which asks the
// deacon) said "set" for the same file. One grammar, or the two surfaces
// disagree about the same bytes.
const lineIndex = (lines: string[], key: string): number =>
  lines.findIndex((l) => {
    const rest = l.trimStart().slice(key.length);
    return l.trimStart().startsWith(key) && rest.trimStart().startsWith("=");
  });

function envValueOf(lines: string[], key: string): string | undefined {
  const i = lineIndex(lines, key);
  if (i < 0) return undefined;
  return lines[i]?.slice((lines[i]?.indexOf("=") ?? -1) + 1).trim();
}

const slotsOf = (env: string): string[] =>
  Array.from({ length: MAX_KEY_SLOTS - 1 }, (_, i) => `${env}_${i + 2}`);

const mask = (v: string): string =>
  isLocked(v) ? "(locked)" : v.length <= 4 ? "••••" : `••••${v.slice(-4)}`;

type ReadSecret = () => string;
const readStdin: ReadSecret = () => readFileSync(0, "utf8");

export function keysCommand(
  profile: string,
  args: string[],
  readSecret: ReadSecret = readStdin,
): number | Promise<number> {
  const home = regentHome(profile);
  const all = args.includes("--all");
  const [sub = "list", name, ...rest] = args.filter((a) => a !== "--all");
  switch (sub) {
    case "list":
      return listKeys(home, all);
    case "set":
      return setKey(home, name, rest, readSecret);
    case "rm":
    case "remove":
    case "delete":
      return removeKey(home, name);
    case "lock":
      return lockKeys(home);
    case "unlock":
      return unlockKeys(home);
    default:
      printError(`unknown subcommand: keys ${sub}. Use list | set | rm | move | lock | unlock`);
      return 1;
  }
}

/** The keys that are set; with `all`, also the many that could be. */
function listKeys(home: string, all: boolean): number {
  const lines = readLines(home);
  const isSet = (env: string): boolean =>
    [env, ...slotsOf(env)].some((name) => Boolean(envValueOf(lines, name)));
  const listed = all ? MANAGED_KEYS : MANAGED_KEYS.filter((row) => isSet(row.env));
  out(style.heading(all ? "API keys" : `API keys: ${listed.length} set`));
  // One section per group, in first-appearance order. Printing a heading
  // whenever the group changed reprinted it: OLLAMA_API_KEY is a LOCAL row
  // sitting amid the hosted models, and the run-it-yourself servers close the
  // list — so "AI models" and "Local models" each appeared twice, and the
  // second heading read as though the first section had ended.
  const sections = new Map<KeyGroup, ManagedKey[]>();
  for (const row of listed) {
    const existing = sections.get(row.group);
    if (existing === undefined) sections.set(row.group, [row]);
    else existing.push(row);
  }
  for (const [group, rows] of sections) {
    out(`\n${style.heading(group)}`);
    for (const { env, label } of rows) {
      const v = envValueOf(lines, env);
      const status = v ? style.pass(`set ${mask(v)}`) : style.grey("not set");
      out(`  ${env.padEnd(24)} ${status}  ${style.grey(label)}`);
      for (const [i, numbered] of slotsOf(env).entries()) {
        const slot = i + 2;
        const numberedValue = envValueOf(lines, numbered);
        if (numberedValue) {
          out(
            `  ${numbered.padEnd(24)} ${style.pass(`set ${mask(numberedValue)}`)}  ${style.grey(`${label} (${slot})`)}`,
          );
        }
      }
    }
  }
  // Surface any other (unmanaged, non-protected) keys present so nothing hides.
  const known = new Set(MANAGED_KEYS.map((m) => m.env));
  const extras = lines
    .map((l) => l.trimStart().split("=", 1)[0]?.trim() ?? "")
    .filter((k) => k && !k.startsWith("#") && !known.has(k) && !PROTECTED.has(k));
  if (extras.length > 0) out(style.grey(`  other: ${[...new Set(extras)].join(", ")}`));
  out("");
  if (!all) out(style.grey("every key you could set: regent keys list --all"));
  out(style.grey(lockState(lines)));
  out(style.grey("set:  regent keys set <NAME>   (it asks for the key and hides it)"));
  out(style.grey("remove: regent keys rm <NAME>"));
  out(style.grey("REGENT_API_KEY (a custom endpoint's key) is managed by `regent setup`."));
  return 0;
}

function setKey(
  home: string,
  name: string | undefined,
  args: readonly string[],
  readSecret: ReadSecret,
): number | Promise<number> {
  if (!name) {
    printError("which key? regent keys set <NAME>   (the names: regent keys list --all)");
    return 1;
  }
  const key = name.trim().toUpperCase();
  if (!/^[A-Z][A-Z0-9_]*$/.test(key)) {
    printError("key names may contain only uppercase letters, digits, and underscores");
    return 1;
  }
  if (PROTECTED.has(key)) {
    printError(`${key} is the AI-model key. Set it with \`regent setup\`, not here.`);
    return 1;
  }
  if (!isSettableKey(key)) {
    printError(`${key} is not in Regent's managed key catalog`);
    return 1;
  }
  if (args.length === 0 && process.stdin.isTTY) {
    return hiddenLine(`Paste ${key}, then Enter (it stays hidden): `).then((typed) => {
      if (typed?.trim()) return saveKey(home, key, typed);
      printError("nothing was saved");
      return 1;
    });
  }
  if (args.length === 0) {
    printError(`run \`regent keys set ${key}\` in a terminal: it asks for the key and hides it`);
    return 1;
  }
  if (args.length !== 1 || !["--stdin", "-"].includes(args[0] ?? "")) {
    printError(
      `a key typed here stays in your command history. \`regent keys set ${key}\` alone asks for it, or pipe it to \`regent keys set ${key} --stdin\``,
    );
    return 1;
  }
  let streamed: string;
  try {
    streamed = readSecret();
  } catch (error) {
    printError(`could not read the key from stdin: ${String(error)}`);
    return 1;
  }
  return saveKey(home, key, streamed);
}

function saveKey(home: string, key: string, streamed: string): number {
  // A normal pipe contributes one final line ending. Remove that transport
  // delimiter, then reject every remaining line break/NUL so one value can
  // never inject another NAME=VALUE assignment into `.env`.
  const value = streamed.replace(/\r?\n$/, "");
  if (/[\r\n\0]/.test(value)) {
    printError("provider keys must be a single line and cannot contain NUL bytes");
    return 1;
  }
  if (!value.trim()) {
    printError(`there was no value for ${key}`);
    return 1;
  }
  let existed = false;
  try {
    existed = updateDotenv(envPath(home), { [key]: value.trim() }).has(key);
  } catch (error) {
    printError(`could not save ${key}: ${String(error)}`);
    return 1;
  }
  out(`${style.pass("✓")} ${key} ${existed ? "updated" : "added"} (${mask(value.trim())})`);
  out(style.grey("applies on your next chat / gateway start."));
  return 0;
}

function removeKey(home: string, name: string | undefined): number {
  if (!name) {
    printError("usage: regent keys rm <NAME>");
    return 1;
  }
  const key = name.trim().toUpperCase();
  if (!/^[A-Z][A-Z0-9_]*$/.test(key)) {
    printError("key names may contain only uppercase letters, digits, and underscores");
    return 1;
  }
  if (PROTECTED.has(key)) {
    printError(`${key} is protected and cannot be removed here.`);
    return 1;
  }
  if (!isRemovableKey(key)) {
    printError(`${key} is not in Regent's managed key catalog`);
    return 1;
  }
  let removed = false;
  try {
    removed = updateDotenv(envPath(home), { [key]: null }).has(key);
  } catch (error) {
    printError(`could not remove ${key}: ${String(error)}`);
    return 1;
  }
  if (!removed) {
    out(style.grey(`${key} is not set: nothing to remove.`));
    return 0;
  }
  out(`${style.pass("✓")} ${key} removed`);
  return 0;
}
