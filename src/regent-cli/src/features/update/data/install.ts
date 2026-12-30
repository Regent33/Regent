// Where this copy of Regent lives, which versions it can go back to, and the
// one step that makes another version the active one. The folder of a running
// version is never written to.
import { Database } from "bun:sqlite";
import {
  closeSync,
  fsyncSync,
  lstatSync,
  mkdirSync,
  openSync,
  readFileSync,
  readlinkSync,
  realpathSync,
  renameSync,
  rmSync,
  symlinkSync,
  writeSync,
} from "node:fs";
import { basename, join, relative } from "node:path";
import { LAUNCHER_MARK, posixLauncher, windowsLauncher } from "../domain/launcher.ts";
import { UpdateProblem } from "../domain/problem.ts";
import { isVersion, RELEASES } from "../domain/release.ts";

/** In a history: the copy the one-line installer put in `bin`. */
export const FIRST_COPY = "bin";
const WINDOWS = process.platform === "win32";

export interface Install {
  readonly root: string;
  readonly bin: string;
  readonly versions: string;
  /** The file `regent` starts once there is a versions folder. */
  readonly launcher: string;
  /** Linux and macOS: the link on PATH. Windows has the bin folder on PATH. */
  readonly publicLink: string;
}

export interface Where {
  /** The program that is running. */
  readonly exe: string;
  /** Folders the one-line installer uses: $REGENT_HOME, ~/.regent. */
  readonly roots: readonly string[];
  readonly linkDir: string;
  /** REGENT_DEACON_PATH, when set. */
  readonly pin?: string | undefined;
}

export function findInstall({ exe, roots, linkDir, pin }: Where): Install {
  const refuse = (what: string, todo: string) =>
    new UpdateProblem("look at this installation", what, todo);
  if (!/^regent-cli(\.exe)?$/i.test(basename(exe))) {
    throw refuse("this Regent runs from its source code", "Update the source and build it again.");
  }
  const setup = `Close Regent and run the newer Regent Setup from ${RELEASES}/latest.`;
  if (pin) {
    throw refuse(
      `REGENT_DEACON_PATH makes the Regent App and this command share one engine: ${pin}. ` +
        "Updating only this command would leave two versions working on the same chats",
      `${setup} It updates both. If you set that variable yourself, remove it and try again.`,
    );
  }
  for (const folder of roots) {
    const root = real(folder);
    const inside = relative(root, real(exe)).replaceAll("\\", "/");
    if (/^(bin|versions\/\d+\.\d+\.\d+)\/[^/]+$/i.test(inside)) {
      const bin = join(root, "bin");
      return {
        root,
        bin,
        versions: join(root, "versions"),
        launcher: join(bin, WINDOWS ? "regent.cmd" : "regent"),
        publicLink: join(linkDir, "regent"),
      };
    }
  }
  throw refuse(`this copy wasn't put here by the one-line installer: ${exe}`, setup);
}

/** The active version first, then the ones to go back to. Never empty. */
export function history(place: Install): string[] {
  if (!launcherInPlace(place)) return [FIRST_COPY];
  const lines = read(join(place.versions, "current")).split(/\r?\n/);
  const known = lines.filter((line) => line === FIRST_COPY || isVersion(line));
  return known[0] !== undefined && known[0] === lines[0] ? known : [FIRST_COPY];
}

/** The folder with the programs of one entry of the history. */
export const folderOf = (place: Install, entry: string): string =>
  entry === FIRST_COPY ? place.bin : join(place.versions, entry);

/** False until the first update, and again after the one-line installer ran. */
export function launcherInPlace(place: Install): boolean {
  if (!WINDOWS && linkTarget(place.publicLink) === join(place.bin, "regent-cli")) return false;
  return read(place.launcher).includes(LAUNCHER_MARK);
}

/** Makes `entries[0]` active. One rename decides, so there is no halfway. */
export function switchTo(place: Install, entries: readonly string[]): void {
  const ready = launcherInPlace(place);
  mkdirSync(place.versions, { recursive: true });
  replace(join(place.versions, "current"), `${entries.join("\n")}\n`, 0o644);
  if (ready) return;
  // Until the launcher is there, nothing reads the file written above.
  replace(place.launcher, WINDOWS ? windowsLauncher : posixLauncher(place.root), 0o755);
  if (WINDOWS || linkTarget(place.publicLink) !== join(place.bin, "regent-cli")) return;
  const next = `${place.publicLink}.${process.pid}.tmp`;
  symlinkSync(place.launcher, next);
  renameSync(next, place.publicLink);
}

/** One update at a time. The system drops the lock when its process ends. */
export function takeLock(versions: string): () => void {
  mkdirSync(versions, { recursive: true });
  const lock = new Database(join(versions, "update.lock"));
  try {
    lock.run("PRAGMA busy_timeout = 0");
    lock.run("BEGIN EXCLUSIVE");
  } catch {
    lock.close();
    throw new UpdateProblem(
      "start the update",
      "another update is running",
      "Wait until it is done, then try again.",
    );
  }
  return () => {
    lock.run("ROLLBACK");
    lock.close();
  };
}

/** Windows keeps a file or folder busy for a moment after a scan or an exit. */
export function moveInto(from: string, to: string): void {
  for (let attempt = 1; ; attempt++) {
    try {
      renameSync(from, to);
      return;
    } catch (cause) {
      const code = (cause as NodeJS.ErrnoException).code ?? "";
      if (!WINDOWS || !["EPERM", "EACCES", "EBUSY"].includes(code) || attempt === 20) throw cause;
      Bun.sleepSync(250);
    }
  }
}

function replace(path: string, text: string, mode: number): void {
  const next = `${path}.${process.pid}.tmp`;
  try {
    const fd = openSync(next, "w", mode);
    try {
      writeSync(fd, text);
      fsyncSync(fd);
    } finally {
      closeSync(fd);
    }
    moveInto(next, path);
  } catch (cause) {
    rmSync(next, { force: true });
    throw cause;
  }
}

function read(path: string): string {
  try {
    return readFileSync(path, "utf8");
  } catch {
    return "";
  }
}

function real(path: string): string {
  try {
    return realpathSync.native(path);
  } catch {
    return path;
  }
}

function linkTarget(path: string): string | null {
  try {
    return lstatSync(path).isSymbolicLink() ? readlinkSync(path) : null;
  } catch {
    return null;
  }
}
