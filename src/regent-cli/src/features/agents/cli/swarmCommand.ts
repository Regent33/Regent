// `regent swarm [status|on|off|<2-20>]`, also `/swarm …` in the chat: whether
// Regent shares a bigger request out between agents, and how many of them work
// at the same time. Ultra goes by the same number. What it prints is read back
// from the deacon, so it is what holds, not what was asked for.
import { out, printError } from "@app/cli/runtime.ts";
import type { IRpcClient } from "@shared/kernel/contracts.ts";
import { style } from "@shared/ui/style.ts";

export interface SwarmIo {
  line(s: string): void;
  error(s: string): void;
}

const USAGE = "usage: regent swarm [on | off | <number of agents, 2 to 20> | status]";

interface Config {
  swarm?: { enabled?: boolean; agents?: number };
  model?: { effort?: string; thinking?: boolean };
}

/** What the words change: `on 5` sets both, a number alone keeps the switch. */
function wanted(words: readonly string[]): Record<string, unknown>[] | undefined {
  const changes: Record<string, unknown>[] = [];
  for (const word of words) {
    if (word === "on" || word === "off")
      changes.push({ path: "swarm.enabled", value: word === "on" });
    else if (/^\d+$/.test(word)) changes.push({ path: "swarm.agents", value: Number(word) });
    else return undefined;
  }
  const paths = changes.map((change) => change.path);
  return new Set(paths).size === paths.length ? changes : undefined;
}

export async function swarmCommand(
  client: IRpcClient,
  args: string[],
  io: SwarmIo = { line: out, error: printError },
): Promise<number> {
  const words = args.map((word) => word.toLowerCase());
  const asks = words.length === 0 || (words.length === 1 && words[0] === "status");
  const changes = asks ? [] : wanted(words);
  if (changes === undefined) {
    io.error(USAGE);
    return 1;
  }
  for (const change of changes) {
    const set = await client.call("config.set", change, 30_000);
    if (!set.ok) {
      io.error(set.error.message);
      return 1;
    }
  }
  const read = await client.call<Config>("config.get", {}, 30_000);
  if (!read.ok) {
    io.error(read.error.message);
    return 1;
  }
  // The deacon leaves it out while nobody has changed it.
  const { enabled = false, agents = 3 } = read.value.swarm ?? {};
  const { effort, thinking } = read.value.model ?? {};
  const ultra = effort === "ultra" && thinking !== false;
  io.line(`Swarm: ${enabled ? "on" : "off"}, ${agents} agents at a time`);
  io.line(
    style.grey(
      enabled
        ? "Regent shares bigger requests out between them. More agents are faster and cost more."
        : "Regent starts agents only when a request clearly needs them. `regent swarm on` makes him look for it.",
    ),
  );
  io.line(
    style.grey(
      ultra
        ? `Your effort is Ultra: it plans, uses up to ${agents} agents at a time and checks the result, whether the swarm is on or off.`
        : "Ultra (`regent model effort ultra`) uses the same number.",
    ),
  );
  return 0;
}
