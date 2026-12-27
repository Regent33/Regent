// Is anything set up? The engine always names a model, but with no provider and
// no key that is only the one it would start with. `status`, `model` and
// `doctor` have to say the same about it.
import type { IRpcClient } from "@shared/kernel/contracts.ts";

export const NONE_YET = "none yet. `regent setup` chooses one";

/** A key in the shell serves a Regent that has no provider in its settings. */
const shellKey = (): boolean =>
  Boolean(process.env.REGENT_API_KEY || process.env.ANTHROPIC_API_KEY);

export async function nothingYet(client: IRpcClient, hasKey = shellKey()): Promise<boolean> {
  const offered = await client.call<unknown[]>("model.list", {}, 15_000);
  return offered.ok && Array.isArray(offered.value) && offered.value.length === 0 && !hasKey;
}
