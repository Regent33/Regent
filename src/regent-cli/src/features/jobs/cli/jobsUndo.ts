// `regent jobs diff <id>` and `regent jobs undo <id>` (workers T5.2): what a
// background job changed, file by file, and putting it back. Undo restores
// the copies the deacon kept before the job's first write to each file, and
// deletes the files the job created; it refuses while the job still runs.
import { out, printError } from "@app/cli/runtime.ts";
import type { IRpcClient } from "@shared/kernel/contracts.ts";
import { style } from "@shared/ui/style.ts";

interface Change {
  readonly path: string;
  readonly change: string;
}

/** The per-file lines, the git hint and the ceiling note, unstyled. */
export function changeLines(
  changes: readonly Change[],
  gitBase: string | null | undefined,
  note: string,
): string[] {
  const lines =
    changes.length === 0
      ? ["no file changes recorded for this job"]
      : changes.map((c) => `${c.change.padEnd(9)} ${c.path}`);
  if (gitBase) lines.push(`everything since the job started: git diff ${gitBase}`);
  lines.push(note);
  return lines;
}

export async function jobsDiff(client: IRpcClient, id: string | undefined): Promise<number> {
  if (!id) {
    printError("usage: regent jobs diff <job-id>");
    return 1;
  }
  const res = await client.call<{ changes: Change[]; git_base?: string | null; note: string }>(
    "job.diff",
    { id },
    30_000,
  );
  if (!res.ok) {
    printError(res.error.message);
    return 1;
  }
  const lines = changeLines(res.value.changes, res.value.git_base, res.value.note);
  for (const line of lines.slice(0, -1)) out(line);
  out(style.grey(lines[lines.length - 1] ?? ""));
  return 0;
}

export async function jobsUndo(client: IRpcClient, id: string | undefined): Promise<number> {
  if (!id) {
    printError("usage: regent jobs undo <job-id>");
    return 1;
  }
  const res = await client.call<{ undone: Change[]; note: string }>("job.undo", { id }, 60_000);
  if (!res.ok) {
    printError(res.error.message);
    return 1;
  }
  out(style.teal(`undid ${res.value.undone.length} file change(s)`));
  const lines = changeLines(res.value.undone, null, res.value.note);
  for (const line of lines.slice(0, -1)) out(line);
  out(style.grey(lines[lines.length - 1] ?? ""));
  return 0;
}
