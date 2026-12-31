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
import { HELPER_FOLDER, program } from "@shared/infrastructure/helper.ts";

const run = promisify(execFile);
/** Bigger than this isn't something to paste into a message. */
const MAX_FILE_BYTES = 5 * 1024 * 1024;
const MAX_ENTRIES = 300;
/** Text for the model, made by git alone and no program the repository names. */
const PLAIN = ["--no-color", "--no-ext-diff", "--no-textconv"];

/** `git <args>` in `cwd`; its output, or "(nothing)". A nested repository is
 * never asked whether it changed: git would start what its settings name, and
 * a command may have written those (blind review, 2026-12-28). The same goes
 * for a filter that this project's own settings name. */
export async function git(cwd: string, args: readonly string[]): Promise<string> {
  const [verb = "", ...rest] = args;
  const looks = verb === "diff" || verb === "status";
  const own = looks ? ["--ignore-submodules=all"] : [];
  const start = async (...all: string[]) => {
    const { stdout } = await run(
      program("git"),
      ["-C", cwd, "-c", "core.fsmonitor=false", ...all],
      { cwd: HELPER_FOLDER, maxBuffer: 16 * 1024 * 1024, windowsHide: true },
    );
    return stdout;
  };
  try {
    if (looks) {
      const filter = projectFilter(
        await start("config", "--list", "--show-scope", "--includes", "--name-only", "-z"),
      );
      if (filter)
        throw new Error(
          `this project's git settings start a program (${filter}); use git yourself`,
        );
    }
    return (await start(verb, ...own, ...rest)).trim() || "(nothing)";
  } catch (e) {
    const { code, message } = e as { code?: unknown; message?: string };
    if (code !== "ENOENT" || !/spawn|executable/i.test(message ?? "")) throw e;
    throw new Error("this needs git, which isn't installed here");
  }
}

/** The first `filter.…` setting that is the project's and not the person's, from
 * `scope NUL name NUL …`. Git starts it to read a changed file. */
function projectFilter(listing: string): string | undefined {
  const parts = listing.split("\0");
  return parts.find(
    (name, i) =>
      i % 2 === 1 && /^filter\./i.test(name) && /^(local|worktree)$/.test(parts[i - 1] ?? ""),
  );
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
      return git(cwd, ["diff", ...PLAIN]);
    case "staged":
      return git(cwd, ["diff", "--staged", ...PLAIN]);
    case "git":
      return git(cwd, ["log", `-n${commitCount(ref.arg)}`, "--stat", "--patch", ...PLAIN]);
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

/** The branch a folder is on; empty outside a repository. */
export const branchOf = (cwd: string): Promise<string> =>
  git(cwd, ["branch", "--show-current"]).then(
    (said) => (said === "(nothing)" ? "" : said.trim()),
    () => "",
  );
