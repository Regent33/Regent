// `regent kanban remove|archive|unarchive <id> [<id> …]` and `regent kanban clear`:
// tasks off the board, for good or put away. The App's page does the same.
import { askOnTerminal } from "@app/cli/askOnTerminal.ts";
import { out, printError } from "@app/cli/runtime.ts";
import type { Task } from "@features/kanban/domain/task.ts";
import type { IRpcClient } from "@shared/kernel/contracts.ts";
import { style } from "@shared/ui/style.ts";

const WORDS = "delete all";

const STEPS = {
  remove: { done: "removed", why: "it is gone already, or an agent works on it" },
  archive: { done: "archived", why: "it isn't on the board, or an agent works on it" },
  unarchive: { done: "back on the board", why: "it isn't in the archive" },
} as const;

/** Removes each, or puts it into the archive or back; says which stayed. 0 when none did. */
export async function removeTasks(
  client: IRpcClient,
  ids: readonly string[],
  step: keyof typeof STEPS = "remove",
): Promise<number> {
  if (ids.length === 0) {
    const all = step === "remove" ? "   (all of them: regent kanban clear)" : "";
    printError(`usage: regent kanban ${step} <id> [<id> …]${all}`);
    return 1;
  }
  let gone = 0;
  for (const id of ids) {
    const res = await client.call<{ ok: boolean }>(`kanban.${step}`, { id }, 15_000);
    if (res.ok && res.value.ok) gone += 1;
    else printError(res.ok ? `${id}: ${STEPS[step].why}` : res.error.message);
  }
  if (gone > 0)
    out(`${style.pass("✓")} ${gone === 1 ? "1 task" : `${gone} tasks`} ${STEPS[step].done}`);
  return gone === ids.length ? 0 : 1;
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
