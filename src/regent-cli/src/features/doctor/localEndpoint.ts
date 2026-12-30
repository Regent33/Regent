// Does the server you run answer? Split from diagnostics.ts (file-size rule).
import type { ProviderInfo } from "./diagnostics.ts";

export interface LocalEndpointProbe {
  readonly ok: boolean;
  readonly detail: string;
}

interface LocalEndpointProbeOptions {
  readonly fetch?: typeof fetch;
  readonly timeoutMs?: number;
  readonly apiKey?: string;
}

/** Where a server you run says which models it has. */
export function modelsUrl(kind: string, address: string): string | undefined {
  try {
    const url = new URL(address);
    const basePath = url.pathname.replace(/\/+$/, "");
    const suffix =
      kind === "ollama" ? "/api/tags" : basePath.endsWith("/v1") ? "/models" : "/v1/models";
    url.pathname = `${basePath}${suffix}`;
    url.search = "";
    url.hash = "";
    return url.toString();
  } catch {
    return undefined;
  }
}

/**
 * Fast, read-only reachability check for a configured self-hosted provider.
 * It deliberately uses model discovery instead of a completion, so Doctor
 * neither spends tokens nor requires an API key for a normal local install.
 */
export async function probeLocalProviderEndpoint(
  info: ProviderInfo,
  options: LocalEndpointProbeOptions = {},
): Promise<LocalEndpointProbe> {
  const url = info.isLocal ? modelsUrl(info.kind, info.endpoint) : undefined;
  if (!url) {
    return {
      ok: false,
      detail: `invalid local endpoint '${info.endpoint}' - correct providers.${info.provider}.base_url`,
    };
  }

  const timeoutMs = options.timeoutMs ?? 2_000;
  const headers = options.apiKey ? { Authorization: `Bearer ${options.apiKey}` } : undefined;
  try {
    const response = await (options.fetch ?? fetch)(url, {
      method: "GET",
      ...(headers ? { headers } : {}),
      signal: AbortSignal.timeout(timeoutMs),
    });
    if (response.ok) {
      return { ok: true, detail: `reachable at ${url} (HTTP ${response.status})` };
    }
    const status = response.statusText
      ? `HTTP ${response.status} ${response.statusText}`
      : `HTTP ${response.status}`;
    return {
      ok: false,
      detail: `reached ${url}, but model discovery returned ${status}`,
    };
  } catch (error) {
    const message = error instanceof Error && error.message ? error.message : String(error);
    const timedOut = error instanceof Error && error.name === "TimeoutError";
    return {
      ok: false,
      detail: timedOut
        ? `connection to ${url} timed out after ${timeoutMs}ms - start ${info.kind} or correct providers.${info.provider}.base_url`
        : `connection failed to ${url} - start ${info.kind} or correct providers.${info.provider}.base_url (${message})`,
    };
  }
}
