// What can follow the `@` that is being typed: files and folders of the chat's
// working folder, one level at a time, and the references without a path.
import { type Dirent, readdirSync } from "node:fs";
import { resolve } from "node:path";
import { isSecretFile } from "@features/chat/domain/refs.ts";

export interface RefChoice {
  readonly name: string;
  readonly description: string;
  /** What stands in the message once it is chosen. */
  readonly put: string;
}

const MOST = 200;
const NOT_OFFERED = new Set(["node_modules", "target", "__pycache__"]);

const WORDS: readonly RefChoice[] = [
  { name: "@url:", description: "a web page: its address follows", put: "@url:" },
  { name: "@diff", description: "your changes that aren't committed yet", put: "@diff " },
  { name: "@staged", description: "your changes that are staged", put: "@staged " },
  { name: "@git:", description: "the last commits: @git:3", put: "@git:" },
];

const quoted = (path: string) => (/\s/.test(path) ? `"${path}"` : path);

function entriesOf(folder: string): Dirent[] {
  try {
    return readdirSync(folder, { withFileTypes: true });
  } catch {
    return []; // not a folder, or not ours to read
  }
}

export function refChoices(typed: string, cwd: string, home: string): RefChoice[] {
  const asked = typed.replace(/^(file|folder):/, "").replace(/^"/, "");
  const inside = asked.slice(0, Math.max(asked.lastIndexOf("/"), asked.lastIndexOf("\\")) + 1);
  const start = asked.slice(inside.length).toLowerCase();
  const offered = entriesOf(resolve(cwd, inside || "."))
    .filter(({ name }) => name.toLowerCase().startsWith(start) && !NOT_OFFERED.has(name))
    .filter(({ name }) => start.startsWith(".") || !name.startsWith("."))
    .filter((e) => e.isDirectory() || !isSecretFile(resolve(cwd, inside, e.name), home))
    .sort((a, b) => a.name.localeCompare(b.name))
    .slice(0, MOST)
    .map((e): RefChoice => {
      const path = inside + e.name;
      if (!e.isDirectory())
        return { name: `@${path}`, description: "", put: `@file:${quoted(path)} ` };
      // No closing quote: the next level is still to be typed.
      const open = /\s/.test(path) ? `@"${path}/` : `@${path}/`;
      return { name: `@${path}/`, description: "folder", put: open };
    });
  const whole = quoted(inside.replace(/[\\/]+$/, ""));
  const here = { name: `@${inside}`, description: "the list of this folder" };
  if (inside && !start) return [{ ...here, put: `@folder:${whole} ` }, ...offered];
  return [...offered, ...WORDS.filter((w) => !inside && w.name.slice(1).startsWith(typed))];
}
