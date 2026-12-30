// `regent status` — a compact snapshot of the engine's state (status.get).
import { out, printError } from "@app/cli/runtime.ts";
import { NONE_YET, nothingYet } from "@features/inspect/cli/nothingYet.ts";
import type { IRpcClient } from "@shared/kernel/contracts.ts";
import { displayModel } from "@shared/ui/displayModel.ts";
import { style } from "@shared/ui/style.ts";
import { fmtTime } from "@shared/ui/time.ts";

interface Status {
  model: string;
  cron: { jobs: number; enabled: number; next_run_at: number | null } | null;
}

export async function statusCommand(client: IRpcClient): Promise<number> {
  const res = await client.call<Status>("status.get", {}, 15_000);
  if (!res.ok) {
    printError(res.error.message);
    return 1;
  }
  const s = res.value;
  const none = await nothingYet(client);
  out(style.heading("Regent status"));
  const model = none ? NONE_YET : style.value(displayModel(s.model));
  out(`  ${"model".padEnd(16)} ${model}`);
  if (s.cron) {
    const next = s.cron.next_run_at ? `  (next ${fmtTime(s.cron.next_run_at)})` : "";
    out(`  ${"scheduled jobs".padEnd(16)} ${s.cron.enabled} of ${s.cron.jobs} on${next}`);
  }
  return 0;
}
