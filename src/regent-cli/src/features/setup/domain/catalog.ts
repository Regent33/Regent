// The supported-provider catalog behind the setup wizard's pickers. Served by
// the deacon (`providers.catalog` — ProviderKind::ALL + curated models), so
// the CLI never carries a duplicate list that could drift.
import { modelsUrl } from "@features/doctor/localEndpoint.ts";
import type { IRpcClient } from "@shared/kernel/contracts.ts";
import { DEFAULT_BASE } from "@shared/kernel/providerEndpoints.ts";
import type { Result } from "@shared/kernel/result.ts";

export interface ProviderInfo {
  readonly name: string;
  readonly key_env: string;
  readonly host: string;
  readonly needs_key: boolean;
  readonly models: readonly string[];
}

/** The address of a server you run: as typed, `http://` added when it is left
 * out, or the usual one for nothing. Undefined: that is no address. */
export function serverAddress(kind: string, typed: string): string | undefined {
  const text = typed.trim().replace(/\/+$/, "") || DEFAULT_BASE[kind] || "";
  const address = text.includes("://") ? text : `http://${text}`;
  return /^https?:\/\/[^\s/]+(\/\S*)?$/.test(address) ? address : undefined;
}

/** The models a server you run has; undefined when it doesn't answer. */
export async function localModels(kind: string, address: string): Promise<string[] | undefined> {
  try {
    const answer = await fetch(modelsUrl(kind, address) ?? "", {
      signal: AbortSignal.timeout(1500),
    });
    const { models, data } = (await answer.json()) as {
      models?: { name: string }[];
      data?: { id: string }[];
    };
    return models?.map((m) => m.name) ?? data?.map((m) => m.id) ?? [];
  } catch {
    return undefined;
  }
}

/** An address where nobody answers: is it off, or typed wrong? */
export function nothingAt(name: string, address: string): string {
  const get = name === "ollama" ? " (Ollama comes from https://ollama.com)" : "";
  return `Nothing answers at ${address}. Start the server there, or check the address${get}.`;
}

export async function fetchCatalog(
  client: IRpcClient,
): Promise<Result<readonly ProviderInfo[], Error>> {
  const res = await client.call<ProviderInfo[]>("providers.catalog", {}, 15_000);
  if (!res.ok) return { ok: false, error: new Error(res.error.message) };
  return { ok: true, value: res.value };
}
