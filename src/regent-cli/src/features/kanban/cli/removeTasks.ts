// `regent kanban remove <id> [<id> …]` and `regent kanban clear`: tasks off the
// board, for good. The App's page does the same, with the same words to type.
import { out, printError } from "@app/cli/runtime.ts";
import type { Task } from "@features/kanban/domain/task.ts";
import type { IRpcClient } from "@shared/kernel/contracts.ts";
import { style } from "@shared/ui/style.ts";

const WORDS = "delete all";

/** Removes each; says which stayed. 0 when all are gone. */
export async function removeTasks(client: IRpcClient, ids: readonly string[]): Promise<number> {
  if (ids.length === 0) {
    printError("usage: regent kanban remove <id> [<id> …]   (all of them: regent kanban clear)");
    return 1;
  }
  let gone = 0;
  for (const id of ids) {
    const res = await client.call<{ ok: boolean }>("kanban.remove", { id }, 15_000);
    if (res.ok && res.value.ok) gone += 1;
    else
      printError(res.ok ? `${id}: it is gone already, or an agent works on it` : res.error.message);
  }
  if (gone > 0) out(`${style.pass("✓")} ${gone === 1 ? "1 task" : `${gone} tasks`} removed`);
  return gone === ids.length ? 0 : 1;
}

async function askOnTerminal(question: string): Promise<string> {
  if (!process.stdin.isTTY) return "";
  const { createInterface } = await import("node:readline/promises");
  const rl = createInterface({ input: process.stdin, output: process.stdout });
  try {
    return await rl.question(question);
  } finally {
    rl.close();
  }
}

/** Every task, after the words are typed. `--yes` is for a script. */
export async function clearBoard(
  client: IRpcClient,
  args: readonly string[],
  ask: (question: string) => Promise<string> = askOnTerminal,
): Promise<number> {
  const res = await client.call<Task[]>("kanban.list", {}, 15_000);
  if (!res.ok) {
    printError(res.error.message);
    return 1;
  }
  if (res.value.length === 0) {
    out(style.grey("the board is empty"));
    return 0;
  }
  if (!args.includes("--yes")) {
    out(`${res.value.length} tasks and their results go for good. Files that were made stay.`);
    if ((await ask(`Type "${WORDS}" to go on: `)).trim().toLowerCase() !== WORDS) {
      printError("nothing was removed");
      return 1;
    }
  }
  return removeTasks(
    client,
    res.value.map((task) => task.id),
  );
}
