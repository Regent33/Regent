// `regent tools list|enable|disable`. `list` queries the deacon's catalog;
// enable/disable change `tools.disabled` through the deacon's validated config
// write (the deacon honors it at catalog-build time on the next run).
import { out, printError, printJson } from "@app/cli/runtime.ts";
import {
  explainConfigFailure,
  readConfigKey,
  setConfigKeys,
} from "@features/inspect/cli/deaconConfig.ts";
import { PLAIN } from "@features/tools/domain/plainWords.ts";
import { regentHome } from "@shared/infrastructure/deacon/locate.ts";
import type { IRpcClient } from "@shared/kernel/contracts.ts";
import { style } from "@shared/ui/style.ts";

/** The first sentence of what a tool says to the model, cut between two words
 * when it is longer than the line. */
export function inShort(text: string, room: number): string {
  const first = (/^.*?[.!?](?=\s|$)/s.exec(text)?.[0] ?? text)
    .replace(/\s+/g, " ")
    .replace(/`/g, "");
  if (first.length <= room) return first;
  const cut = first.slice(0, Math.max(1, room - 1));
  return `${cut.slice(0, cut.lastIndexOf(" ") > 0 ? cut.lastIndexOf(" ") : cut.length)}…`;
}

export function toolsCommand(client: IRpcClient, profile: string, args: string[]): Promise<number> {
  const [verb, ...rest] = args;
  if (verb !== "enable" && verb !== "disable") return list(client, args.includes("--json"));
  const name = rest.find((a) => !a.startsWith("--"));
  return toolsSetCommand(client, profile, verb, name, rest.includes("--force"));
}

async function list(client: IRpcClient, json: boolean): Promise<number> {
  const res = await client.call<
    Array<{ name: string; description: string; toolset: string; enabled: boolean }>
  >("tools.list", {}, 30_000);
  if (!res.ok) {
    printError(res.error.message);
    return 1;
  }
  if (json) return printJson(res.value);
  const room = process.stdout.isTTY ? (process.stdout.columns ?? 100) - 26 : Infinity;
  for (const t of res.value) {
    const mark = t.enabled ? style.teal("●") : style.grey("○");
    const does = Object.hasOwn(PLAIN, t.name) ? PLAIN[t.name] : t.description;
    out(`${mark} ${t.name.padEnd(22)} ${style.grey(inShort(does ?? "", room))}`);
  }
  return 0;
}

export async function toolsSetCommand(
  client: IRpcClient,
  profile: string,
  action: "enable" | "disable",
  name: string | undefined,
  force = false,
): Promise<number> {
  if (!name) {
    printError(`usage: regent tools ${action} <tool>`);
    return 1;
  }
  const home = regentHome(profile);
  // Read through the deacon, not by parsing config.yaml here: an unreadable
  // file has to stop the command, and this used to swallow the parse error and
  // "start fresh", writing back a config with everything else deleted.
  const current = readConfigKey(home, "tools.disabled");
  if (current === undefined) {
    printError("cannot read the current tool list: `regent config validate` says why");
    return 1;
  }
  const set = new Set(Array.isArray(current) ? current.filter((x) => typeof x === "string") : []);
  if (!set.has(name) && !force) {
    // A mistyped name used to be written down and called "disabled".
    const all = await client.call<Array<{ name: string }>>("tools.list", {}, 30_000);
    if (!all.ok) {
      printError(all.error.message);
      return 1;
    }
    if (!all.value.some((t) => t.name === name)) {
      printError(
        `no tool named "${name}" (regent tools list shows them). A connector that isn't ` +
          "running keeps its tools off that list: add --force to change one anyway.",
      );
      return 1;
    }
  }
  if (action === "disable") set.add(name);
  else set.delete(name);

  const r = setConfigKeys(home, [["tools.disabled", [...set]]]);
  if (r.status !== "ok") {
    printError(explainConfigFailure(r));
    return 1;
  }
  out(action === "disable" ? `disabled ${style.teal(name)}` : `enabled ${style.teal(name)}`);
  out(style.grey("(from the next `regent` command on)"));
  return 0;
}
