// Reads `@` references (domain/refs.ts) in the chat's working folder. It is
// the person's own terminal reading what they named, the same as pasting it:
// the agent's tools, and their jail, aren't involved.
import { execFile } from "node:child_process";
import { readdir, readFile, realpath, stat } from "node:fs/promises";
import { resolve } from "node:path";
import { promisify } from "node:util";
import {
  commitCount,
  findRefs,
  isSecretFile,
  type Ref,
  textOf,
  withRefs,
} from "@features/chat/domain/refs.ts";

const run = promisify(execFile);
/** Bigger than this isn't something to paste into a message. */
const MAX_FILE_BYTES = 5 * 1024 * 1024;
const MAX_ENTRIES = 300;

/** `git <args>` in `cwd`; its output, or "(nothing)". */
export async function git(cwd: string, args: readonly string[]): Promise<string> {
  try {
    const { stdout } = await run("git", [...args], { cwd, maxBuffer: 16 * 1024 * 1024 });
    return stdout.trim() || "(nothing)";
  } catch (e) {
    const { code, message } = e as { code?: unknown; message?: string };
    if (code !== "ENOENT" || !/spawn|executable/i.test(message ?? "")) throw e;
    throw new Error("this needs git, which isn't installed here");
  }
}

async function file(path: string, home: string): Promise<string> {
  // Where it really is: a link named notes.txt can point at a key.
  const real = await realpath(path);
  if (isSecretFile(real, home)) throw new Error("keys and Regent's settings stay out of messages");
  const info = await stat(real);
  if (info.isDirectory()) throw new Error("that's a folder; use @folder:");
  if (info.size > MAX_FILE_BYTES) throw new Error(`too big to include (${info.size} bytes)`);
  const bytes = await readFile(real);
  if (bytes.subarray(0, 8192).includes(0)) throw new Error("a binary file; not included");
  return bytes.toString("utf8");
}

async function folder(path: string): Promise<string> {
  const entries = await readdir(path, { withFileTypes: true });
  const names = entries
    .map((e) => (e.isDirectory() ? `${e.name}/` : e.name))
    .sort((a, b) => a.localeCompare(b));
  const more = names.length > MAX_ENTRIES ? `\n… and ${names.length - MAX_ENTRIES} more` : "";
  return names.slice(0, MAX_ENTRIES).join("\n") + more;
}

async function page(url: string): Promise<string> {
  if (!/^https?:\/\//i.test(url)) throw new Error("only http(s) links");
  const res = await fetch(url, { signal: AbortSignal.timeout(10_000) });
  if (!res.ok) throw new Error(`the page answered ${res.status}`);
  const body = await res.text();
  return /html/i.test(res.headers.get("content-type") ?? "") ? textOf(body) : body;
}

function read(ref: Ref, cwd: string, home: string): Promise<string> {
  switch (ref.kind) {
    case "file":
      return file(resolve(cwd, ref.arg), home);
    case "folder":
      return folder(resolve(cwd, ref.arg || "."));
    case "url":
      return page(ref.arg);
    case "diff":
      return git(cwd, ["diff", "--no-color"]);
    case "staged":
      return git(cwd, ["diff", "--staged", "--no-color"]);
    case "git":
      return git(cwd, ["log", `-n${commitCount(ref.arg)}`, "--stat", "--patch", "--no-color"]);
  }
}

/** The last line of an error: git's "fatal: …", not its command line. */
function reason(e: unknown): string {
  if ((e as { code?: string })?.code === "ENOENT") return "not found";
  return (e instanceof Error ? e.message : String(e)).trim().split("\n").pop() ?? "failed";
}

/** The message with every reference read in. One that can't be read stays
 * as typed and comes back in `problems`. */
export async function expandRefs(
  text: string,
  cwd: string,
  home: string,
): Promise<{ text: string; problems: string[] }> {
  const refs = findRefs(text);
  if (refs.length === 0) return { text, problems: [] };
  const problems: string[] = [];
  const bodies = await Promise.all(
    refs.map(async (ref) => {
      try {
        return { ref, body: await read(ref, cwd, home) };
      } catch (e) {
        problems.push(`${ref.raw}: ${reason(e)}`);
        return null;
      }
    }),
  );
  return {
    text: withRefs(
      text,
      bodies.filter((r) => r !== null),
    ),
    problems,
  };
}
