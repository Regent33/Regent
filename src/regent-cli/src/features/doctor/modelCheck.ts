// Whether the chosen model answers. "✓ API key set" said nothing about the most
// common fault: a key that the provider refuses.
import type { IRpcClient } from "@shared/kernel/contracts.ts";
import { inTerminal } from "@shared/utils/inTerminal.ts";

export interface ModelCheck {
  readonly severity: "ok" | "fail";
  readonly detail: string;
}

/** Asks it for one word, which costs next to nothing. */
export async function modelCheck(client: IRpcClient, model: string): Promise<ModelCheck> {
  const res = await client.call<{ ok: boolean; error?: string }>(
    "providers.test",
    { name: model },
    30_000,
  );
  if (res.ok && res.value.ok) return { severity: "ok", detail: `${model} answers` };
  const why = res.ok ? (res.value.error ?? "no answer") : res.error.message;
  return { severity: "fail", detail: `${model}: ${inTerminal(why)}` };
}
