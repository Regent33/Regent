// `regent skills [view|create|opt-out]`, `regent config` — inspection + light
// authoring (`regent model` lives in modelCommand.ts). Mirrors inspect.go (extended).
import { readFileSync } from "node:fs";
import { parseFlags } from "@app/cli/args.ts";
import { out, printError, printJson } from "@app/cli/runtime.ts";
import type { IRpcClient } from "@shared/kernel/contracts.ts";
import { style } from "@shared/ui/style.ts";

export { type ModelIo, modelCommand } from "./modelCommand.ts";

export async function skillsCommand(client: IRpcClient, args: string[]): Promise<number> {
  const json = args.includes("--json");
  const [sub, ...rest] = args.filter((a) => a !== "--json");

  if (sub === "view") {
    const name = rest[0];
    if (!name) {
      printError("usage: regent skills view <name>");
      return 1;
    }
    const res = await client.call<{
      name: string;
      description: string;
      tags: string[];
      body: string;
    }>("skills.view", { name }, 30_000);
    if (!res.ok) {
      printError(res.error.message);
      return 1;
    }
    if (json) return printJson(res.value);
    out(`${style.heading(res.value.name)}  ${style.grey(res.value.tags.join(" "))}`);
    out(style.grey(res.value.description));
    out("");
    out(res.value.body);
    return 0;
  }

  if (sub === "create") {
    const { values, positionals } = parseFlags(rest, {
      description: { type: "string" },
      body: { type: "string" },
      file: { type: "string" },
    });
    const name = positionals[0];
    const description = typeof values.description === "string" ? values.description : "";
    let body = typeof values.body === "string" ? values.body : "";
    if (!body && typeof values.file === "string") {
      try {
        body = readFileSync(values.file, "utf8");
      } catch (e) {
        printError(`cannot read ${values.file}: ${e instanceof Error ? e.message : String(e)}`);
        return 1;
      }
    }
    if (!name || !description || !body) {
      printError(
        "usage: regent skills create <name> --description <d> (--body <text> | --file <path>)",
      );
      return 1;
    }
    const res = await client.call<{ created: string }>(
      "skills.create",
      { name, description, body },
      30_000,
    );
    if (!res.ok) {
      printError(res.error.message);
      return 1;
    }
    out(`created skill ${style.teal(res.value.created)}`);
    return 0;
  }

  if (sub === "opt-out") {
    const name = rest[0];
    if (!name) {
      printError("usage: regent skills opt-out <name>");
      return 1;
    }
    const res = await client.call<{ archived: string }>("skills.opt_out", { name }, 30_000);
    if (!res.ok) {
      printError(res.error.message);
      return 1;
    }
    out(`opted out (archived) ${style.teal(res.value.archived)}`);
    return 0;
  }

  // Default: list.
  const res = await client.call<Array<{ name: string; description: string }>>(
    "skills.list",
    {},
    30_000,
  );
  if (!res.ok) {
    printError(res.error.message);
    return 1;
  }
  if (json) return printJson(res.value);
  if (res.value.length === 0) {
    out(style.grey("no skills yet: the agent learns them from reviewed sessions"));
    return 0;
  }
  for (const s of res.value) out(`${style.teal(s.name.padEnd(24))} ${s.description}`);
  return 0;
}

export async function configCommand(client: IRpcClient): Promise<number> {
  const res = await client.call<unknown>("config.get", {}, 30_000);
  if (!res.ok) {
    printError(res.error.message);
    return 1;
  }
  return printJson(res.value);
}
