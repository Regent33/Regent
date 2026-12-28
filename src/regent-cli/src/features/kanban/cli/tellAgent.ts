// `regent kanban tell`: a word to an agent while it works on a task.
import { out, printError } from "@app/cli/runtime.ts";
import type { IRpcClient } from "@shared/kernel/contracts.ts";
import { style } from "@shared/ui/style.ts";

/** Something to know while its agent works; it reads that before its next step. */
export async function tell(
  client: IRpcClient,
  id: string | undefined,
  text: string,
): Promise<number> {
  if (!id || !text.trim()) {
    printError('usage: regent kanban tell <id> "<what it should know>"');
    return 1;
  }
  const res = await client.call<{ ok: boolean }>("kanban.tell", { id, text }, 15_000);
  if (!res.ok || !res.value.ok) {
    printError(res.ok ? `nobody is working on ${id} right now` : res.error.message);
    return 1;
  }
  out(`${style.pass("✓")} sent; it reads this before its next step`);
  return 0;
}
