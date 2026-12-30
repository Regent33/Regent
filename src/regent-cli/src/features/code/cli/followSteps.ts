// What a `regent code` run does, one line a step: "Executing…" stood there for
// as long as it took, and the end didn't say which files it had changed (blind
// test, 2026-12-30). On stderr, so the plan and the report can be piped.
import { err } from "@app/cli/runtime.ts";
import { COPY } from "@app/config/brand.ts";
import { short, stepOf } from "@features/chat/domain/steps.ts";
import type { IRpcClient } from "@shared/kernel/contracts.ts";
import { style } from "@shared/ui/style.ts";

export function followSteps(client: Pick<IRpcClient, "onNotification">, cwd = process.cwd()) {
  const changed = new Set<string>();
  // What each edit is about to change: only one that worked did.
  const begun = new Map<string, string[][]>();
  const stop = client.onNotification(({ method, params }) => {
    const tool = params.tool;
    if (typeof tool !== "string") return;
    if (method === "tool.complete") {
      const files = begun.get(tool)?.shift() ?? [];
      if (params.is_error === true) return err(style.grey(`  ${COPY.toolSnag(tool)}`));
      for (const file of files) changed.add(file);
      return;
    }
    if (method !== "tool.start") return;
    const { on, adds, dels } = stepOf(params);
    const what = on === undefined ? "" : ` ${short(on, cwd)}`;
    const lines = adds === undefined ? "" : ` +${adds} −${dels ?? 0}`;
    const files =
      adds === undefined || on === undefined ? [] : on.split(", ").map((f) => short(f, cwd));
    begun.set(tool, [...(begun.get(tool) ?? []), files]);
    err(style.grey(`  ${COPY.toolStep(tool, 0)}${what}${lines}`));
  });
  return { stop, changed: changed as ReadonlySet<string> };
}
