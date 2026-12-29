// Unpacks a release archive into an empty folder. A release is a flat list of
// Regent programs and the libraries they load; anything else stops the update
// before a path is ever built from its name.
import { closeSync, fsyncSync, openSync, writeSync } from "node:fs";
import { join } from "node:path";
import { UpdateProblem } from "../domain/problem.ts";
import { tarEntries } from "./tar.ts";
import { zipEntries } from "./zip.ts";

export interface Entry {
  readonly name: string;
  readonly kind: "file" | "folder" | "link";
  readonly size: number;
  readonly read: () => Promise<Buffer>;
}

const PROGRAM = /^regent-[a-z0-9-]+(\.exe)?$/i;
const LIBRARY = /^[a-z0-9][\w.+-]*\.(dll|dylib|so(\.\d+)*)$/i;
const MAX_FILES = 200;
const MAX_FILE = 600 * 1024 * 1024;
const MAX_ALL = 2 * 1024 * 1024 * 1024;

const refuse = (what: string) =>
  new UpdateProblem("unpack", what, "Download the archive again from the official release page.");

export async function unpack(archive: string, into: string): Promise<void> {
  const seen = new Set<string>();
  let total = 0;
  try {
    for await (const entry of archive.endsWith(".zip")
      ? zipEntries(archive)
      : tarEntries(archive)) {
      const name = entry.name.replace(/^(\.\/)+/, "");
      if (entry.kind === "folder" && (name === "" || name === ".")) continue;
      if (/^([\\/]|[a-z]:)/i.test(name) || name.split(/[\\/]/).includes("..")) {
        throw refuse(`"${name}" would land outside its folder`);
      }
      if (entry.kind === "link") throw refuse(`"${name}" is a link`);
      if (/^\._[^\\/]+$/.test(name)) continue; // notes macOS adds beside a file; never written
      if (entry.kind !== "file" || !(PROGRAM.test(name) || LIBRARY.test(name))) {
        throw refuse(`"${name}" doesn't belong in a Regent release`);
      }
      if (seen.has(name.toLowerCase())) throw refuse(`"${name}" is in it twice`);
      seen.add(name.toLowerCase());
      total += entry.size;
      if (entry.size > MAX_FILE || total > MAX_ALL || seen.size > MAX_FILES) {
        throw refuse(`"${name}" makes it too large`);
      }
      write(join(into, name), await entry.read(), PROGRAM.test(name) ? 0o755 : 0o644);
    }
  } catch (cause) {
    if (cause instanceof UpdateProblem) throw cause;
    throw refuse(cause instanceof Error ? cause.message : String(cause));
  }
  for (const needed of ["regent-cli", "regent-deacon"]) {
    if (!seen.has(needed) && !seen.has(`${needed}.exe`)) throw refuse(`${needed} is missing`);
  }
}

/** Written through to the disk, so a power cut can't leave a half program behind a good name. */
function write(path: string, data: Buffer, mode: number): void {
  const fd = openSync(path, "wx", mode);
  try {
    for (let at = 0; at < data.length; ) at += writeSync(fd, data, at);
    fsyncSync(fd);
  } finally {
    closeSync(fd);
  }
}
