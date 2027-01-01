// A command for one yes-or-no setting: `<command> [on|off|status]`. Shows what
// holds after it, as read back, not what was asked for.
import { out, printError } from "@app/cli/runtime.ts";
import type { IRpcClient } from "@shared/kernel/contracts.ts";
import { style } from "@shared/ui/style.ts";

export interface OnOff {
  readonly command: string;
  /** Where it stands in the settings, such as `board.enabled`. */
  readonly path: `${string}.${string}`;
  readonly title: string;
  /** What follows from it. */
  readonly on: string;
  readonly off: string;
}

export async function onOff(
  client: IRpcClient,
  what: OnOff,
  args: readonly string[],
): Promise<number> {
  const word = (args[0] ?? "status").toLowerCase();
  if (args.length > 1 || !["on", "off", "status"].includes(word)) {
    printError(`usage: ${what.command} [on|off|status]`);
    return 1;
  }
  if (word !== "status") {
    const change = { path: what.path, value: word === "on" };
    const set = await client.call("config.set", change, 30_000);
    if (!set.ok) {
      printError(set.error.message);
      return 1;
    }
  }
  const read = await client.call<Record<string, Record<string, unknown>>>("config.get", {}, 30_000);
  if (!read.ok) {
    printError(read.error.message);
    return 1;
  }
  const [section = "", name = ""] = what.path.split(".");
  const on = read.value[section]?.[name] === true;
  out(`${what.title}: ${on ? "on" : "off"}`);
  out(style.grey(on ? what.on : what.off));
  return 0;
}
