import { parseFlags } from "@app/cli/args.ts";
import { out, printError } from "@app/cli/runtime.ts";
import type { IRpcClient } from "@shared/kernel/contracts.ts";
import { style } from "@shared/ui/style.ts";

/** Corrects a task: its title, its details, or both. */
export async function editTask(
  client: IRpcClient,
  id: string | undefined,
  rest: string[],
): Promise<number> {
  const { values, positionals } = parseFlags(rest, { details: { type: "string", alias: "d" } });
  const title = positionals.join(" ").trim() || undefined;
  const body = (values as { details?: string }).details;
  if (!id || (title === undefined && body === undefined)) {
    printError('usage: regent kanban edit <id> ["<new title>"] [--details "..."]');
    return 1;
  }
  const res = await client.call<{ ok: boolean }>("kanban.edit", { id, title, body }, 15_000);
  if (!res.ok || !res.value.ok) {
    printError(res.ok ? `${id}: an agent works on it. Stop it first` : res.error.message);
    return 1;
  }
  out(`${style.pass("✓")} ${id} changed`);
  return 0;
}
