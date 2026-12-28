// `regent profile list|create|switch|rename|delete|picture`: your profiles, the
// ones on the App's Profiles page. Each has a character and notes about you of
// its own; the rest is shared. Not the same as `regent agents` (who do the
// tasks on the board) or `regent space` (a whole separate Regent).
import { parseFlags } from "@app/cli/args.ts";
import { EXIT } from "@app/cli/exit.ts";
import { engineError, ownerIo } from "@app/cli/ownerIo.ts";
import { out, printError } from "@app/cli/runtime.ts";
import type { IRpcClient } from "@shared/kernel/contracts.ts";
import { style } from "@shared/ui/style.ts";
import { pictureCommand } from "./picture.ts";

const USAGE =
  "usage: regent profile list | create <name> | switch <name> | rename <name> <new name> | delete <name> [--force] | picture <name> <file|remove>";

interface Profiles {
  readonly profiles: readonly string[];
  readonly active: string;
}

async function ask<T>(client: IRpcClient, method: string, params: object): Promise<T | null> {
  const res = await client.call<T>(method, { ...params }, 15_000);
  if (res.ok) return res.value;
  printError(engineError(res.error));
  return null;
}

async function list(client: IRpcClient): Promise<number> {
  const found = await ask<Profiles>(client, "profile.list", {});
  if (found === null) return EXIT.failure;
  for (const name of found.profiles) {
    const notes = [
      ...(name === "default" ? ["Regent himself"] : []),
      ...(name === found.active ? ["active"] : []),
    ];
    out(notes.length > 0 ? `${style.teal(name)} ${style.grey(`(${notes.join(", ")})`)}` : name);
  }
  out(
    style.grey("  own: character (regent soul), what it knows about you (regent about), picture"),
  );
  out(
    style.grey("  shared by all profiles: memories, chats, skills, tools, model, keys, settings"),
  );
  return EXIT.ok;
}

async function remove(
  client: IRpcClient,
  name: string,
  force: boolean,
  sure: (question: string) => Promise<boolean>,
): Promise<number> {
  const found = await ask<Profiles>(client, "profile.list", {});
  if (found === null) return EXIT.failure;
  // What can't be deleted is said by the engine, before anybody is asked.
  if (name !== "default" && found.profiles.includes(name) && !force) {
    out(`This deletes ${style.teal(name)}: its character, what it knows about you, its picture.`);
    out("Your memories and chats stay: all profiles share them.");
    if (!(await sure(`Delete ${name} for good?`))) {
      printError("nothing deleted. In a script, add --force");
      return EXIT.failure;
    }
  }
  const gone = await ask<{ active: string }>(client, "profile.delete", { name });
  if (gone === null) return EXIT.failure;
  const now = found.active === name ? `. Now active: ${style.teal(gone.active)}` : "";
  out(`${style.pass("✓")} deleted ${name}${now}`);
  return EXIT.ok;
}

export async function personaProfiles(
  client: IRpcClient,
  args: string[],
  sure = ownerIo.ask,
): Promise<number> {
  const { positionals, values } = parseFlags(args, { force: { type: "boolean" } });
  const [sub, name, to] = positionals;
  if (sub === "list") return list(client);
  if (sub === "picture") return pictureCommand(client, "profile", positionals.slice(1));
  if (name !== undefined) {
    if (sub === "delete") return remove(client, name, values.force === true, sure);
    if (sub === "create" || sub === "switch") {
      if ((await ask(client, `profile.${sub}`, { name })) === null) return EXIT.failure;
      out(
        sub === "create"
          ? `${style.pass("✓")} made ${style.teal(name)}. Talk to it: regent profile switch ${name}`
          : `${style.pass("✓")} active: ${style.teal(name)}, from your next chat on`,
      );
      return EXIT.ok;
    }
    if (sub === "rename" && to !== undefined) {
      if ((await ask(client, "profile.rename", { name, to })) === null) return EXIT.failure;
      out(`${style.pass("✓")} ${name} is now ${style.teal(to)}. It kept everything`);
      return EXIT.ok;
    }
  }
  printError(USAGE);
  return EXIT.usage;
}
