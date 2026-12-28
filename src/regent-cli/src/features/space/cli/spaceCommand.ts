// `regent space list|create|delete`: separate Regents, each with a home of its
// own under ~/.regent-profiles/ (they were called profiles once; now those are
// who you talk to, as in the App). Pure filesystem; no deacon.
// `regent --space <name> <cmd>` runs any command in that home.
import { existsSync, mkdirSync, readdirSync, rmSync, statSync } from "node:fs";
import { homedir } from "node:os";
import { join } from "node:path";
import { BAD_NAME, parseFlags, validName } from "@app/cli/args.ts";
import { EXIT } from "@app/cli/exit.ts";
import { out, printError } from "@app/cli/runtime.ts";
import { style } from "@shared/ui/style.ts";

const NONE =
  "no separate Regents yet. Make one: regent space create <name>. Who you talk to: regent profile list";

const spacesDir = (): string => join(homedir() || ".", ".regent-profiles");

/** `regent --space nope status` made a whole new, empty Regent out of a typo. */
export function unknownSpace(space: string, command: string, dir = spacesDir()): string | null {
  // `setup` makes one on purpose; the others need none.
  const fine = ["setup", "space", "help", "version", "completions"].includes(command);
  if (space === "" || fine || existsSync(join(dir, space))) return null;
  return `there is no separate Regent named '${space}'. Make it: regent space create ${space}   See yours: regent space list`;
}

export function spaceCommand(args: string[], dir = spacesDir()): number {
  const { positionals, values } = parseFlags(args, { force: { type: "boolean" } });
  const [sub, name] = positionals;
  // Before any path is made from it: `delete` removes the whole folder.
  if (name !== undefined && !validName(name)) {
    printError(`"${name}" ${BAD_NAME}`);
    return EXIT.usage;
  }

  if (sub === "create") {
    if (!name) {
      printError("usage: regent space create <name>");
      return 1;
    }
    const path = join(dir, name);
    if (existsSync(path)) {
      out(style.grey(`there is already a separate Regent named '${name}'`));
      return 0;
    }
    mkdirSync(path, { recursive: true, mode: 0o700 });
    out(`${style.pass("✓")} made ${style.teal(name)}, a separate Regent, in ${path}`);
    out(style.grey(`  its own keys, settings and chats. Set it up: regent --space ${name} setup`));
    return 0;
  }

  if (sub === "delete") {
    if (!name) {
      printError("usage: regent space delete <name> --force");
      return 1;
    }
    const path = join(dir, name);
    if (!existsSync(path)) {
      printError(`there is no separate Regent named '${name}'`);
      return 1;
    }
    // Destructive: its home holds state.db + .env secrets. Require --force.
    if (!values.force) {
      printError(
        `this deletes the separate Regent '${name}' with its chats, memories, settings and keys. Add --force to do it`,
      );
      return 1;
    }
    rmSync(path, { recursive: true, force: true });
    out(`${style.pass("✓")} deleted the separate Regent ${style.teal(name)}`);
    return 0;
  }

  // Default: list.
  if (!existsSync(dir)) {
    out(style.grey(NONE));
    return 0;
  }
  const names = readdirSync(dir).filter((n) => {
    try {
      return statSync(join(dir, n)).isDirectory();
    } catch {
      return false;
    }
  });
  if (names.length === 0) {
    out(style.grey(NONE));
    return 0;
  }
  for (const n of names) out(style.teal(n));
  return 0;
}
