// The one way the terminal app starts another program: by its full path, in a
// folder only an administrator can write to. The app itself stands in the
// project, where a command or a download may have left a `git.cmd`, and
// Windows looks there first for a bare name (blind review, 2026-12-28). The
// engine's is `regent_kernel::helper`; `scripts/tests/test_helpers.py` finds a
// start that goes around either.
import { spawnSync } from "node:child_process";
import { realpathSync, statSync } from "node:fs";
import { homedir } from "node:os";
import { delimiter, dirname, extname, isAbsolute, join, relative } from "node:path";

const WINDOWS = process.platform === "win32";
const SYSTEM = join(process.env.SystemRoot || "C:\\Windows", "System32");

/** Where helpers run, so give them full paths. */
export const HELPER_FOLDER = WINDOWS ? SYSTEM : "/";

/** The full path of `name`: from Windows' own folders, then from PATH, never
 * from the folder we stand in. One that isn't here fails to start as always. */
export function program(name: string): string {
  if (isAbsolute(name)) return name;
  const names = WINDOWS && !extname(name) ? [`${name}.exe`, `${name}.cmd`, `${name}.bat`] : [name];
  const system = WINDOWS
    ? [SYSTEM, join(SYSTEM, "WindowsPowerShell", "v1.0"), dirname(SYSTEM)]
    : [];
  const work = workFolder();
  for (const folder of [...system, ...pathFolders()]) {
    for (const file of names.map((n) => join(folder, n))) {
      if (isFile(file) && !(work && (liesIn(folder, work) || liesIn(file, work)))) return file;
    }
  }
  return join(HELPER_FOLDER, name);
}

/** The folders on PATH. A relative one (`.`, or an empty one) means the folder
 * we stand in, so it is left out. */
export const pathFolders = (): string[] =>
  (process.env.PATH ?? "").split(delimiter).filter((dir) => isAbsolute(dir));

/** Runs an editor as the person's shell would, but finds nothing in the project:
 * its `.venv` can be on PATH, and a command may have written there. */
export function openEditor(command: string): { status: number | null; error?: Error } {
  const work = workFolder();
  const own = pathFolders().filter((dir) => !(work && liesIn(dir, work)));
  const others = Object.entries(process.env).filter(([name]) => name.toUpperCase() !== "PATH");
  return spawnSync(command, {
    cwd: HELPER_FOLDER,
    env: { ...Object.fromEntries(others), PATH: own.join(delimiter) },
    stdio: "inherit",
    shell: true,
  });
}

function isFile(path: string): boolean {
  try {
    return statSync(path).isFile();
  } catch {
    return false;
  }
}

/** The folder we stand in, unless the home folder lies in it: no sandbox writes
 * there, and most of the owner's own programs do. */
function workFolder(): string | null {
  const here = process.cwd();
  return liesIn(homedir(), here) ? null : here;
}

function liesIn(path: string, folder: string): boolean {
  try {
    const way = relative(realpathSync(folder), realpathSync(path));
    return way === "" || !(way.startsWith("..") || isAbsolute(way));
  } catch {
    return false;
  }
}
