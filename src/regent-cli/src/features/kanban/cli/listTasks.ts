// `regent kanban list`, and which task somebody means. Split from
// kanbanCommand.ts (file-size rule).
import { idOf } from "@app/cli/pick.ts";
import { out, printError, printJson } from "@app/cli/runtime.ts";
import { COLUMNS, paintStatus, type Task } from "@features/kanban/domain/task.ts";
import type { IRpcClient } from "@shared/kernel/contracts.ts";
import { style } from "@shared/ui/style.ts";
import { renderTable } from "@shared/ui/table.ts";

/** The whole ids for what was typed: ids, the start of one, or a title.
 * Undefined when one of them can mean several; those are listed. */
export async function taskIds(
  client: IRpcClient,
  typed: readonly string[],
  archived = false,
): Promise<string[] | undefined> {
  const tasks = await client.call<Task[]>("kanban.list", archived ? { archived } : {}, 15_000);
  const all = tasks.ok && Array.isArray(tasks.value) ? tasks.value : [];
  const rows = all.map((task) => ({ id: task.id, name: task.title }));
  const ids = typed.map((words) => idOf(rows, words));
  return ids.every((id) => id !== undefined) ? ids : undefined;
}

export async function listTasks(
  client: IRpcClient,
  status: string | undefined,
  json: boolean,
): Promise<number> {
  const archived = status === "archived";
  if (status !== undefined && !archived && !(COLUMNS as readonly string[]).includes(status)) {
    printError(`no "${status}" column: use ${COLUMNS.join(" · ")} · archived`);
    return 1;
  }
  const which = archived ? { archived } : status ? { status } : {};
  const res = await client.call<Task[]>("kanban.list", which, 15_000);
  if (!res.ok) {
    printError(res.error.message);
    return 1;
  }
  if (json) return printJson(res.value);
  if (res.value.length === 0) {
    out(
      style.grey(
        archived
          ? "nothing is archived: regent kanban archive <id>"
          : status
            ? `no "${status}" tasks`
            : "the board is empty: regent kanban create <title>",
      ),
    );
    return 0;
  }
  const where = archived ? "Archived" : 'Board "default"';
  out(style.heading(`${where}: ${res.value.length} task(s)`));
  for (const line of renderTable(res.value, [
    // Whole: it is what `kanban start <id>` and the rest take.
    { header: "ID", get: (t) => t.id, paint: (c) => style.teal(c) },
    { header: "STATUS", get: (t) => t.status, paint: (c, t) => paintStatus(c, t.status) },
    { header: "AGENT", get: (t) => t.assignee ?? "-", paint: (c) => style.grey(c) },
    { header: "TITLE", get: (t) => t.title, flex: true },
  ])) {
    out(line);
  }
  return 0;
}
