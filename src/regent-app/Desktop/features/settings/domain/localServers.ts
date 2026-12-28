// Servers you run on this PC (local Ollama, llama.cpp, LM Studio, vLLM,
// LiteLLM), as the deacon's `providers.local` reports them: one row per kind,
// configured or not. Pure: parsing, the plain-words status, and the config.set
// write that adds one or moves its URL. No key is ever part of it.
import { t } from '@/shared/i18n/t';

export interface LocalServer {
  readonly kind: string;
  readonly label: string;
  /** Plain product name ("llama.cpp server"), for sentences. */
  readonly name: string;
  /** Its config.providers name; undefined = not added yet. */
  readonly provider?: string;
  /** The name to add it under (never one already taken). */
  readonly addAs: string;
  readonly baseUrl: string;
  readonly running: boolean;
  readonly models: readonly string[];
  /** How to start it, e.g. `llama-server -m <model.gguf>`. */
  readonly start: string;
  /** How to get a model onto it, when that is its own step. */
  readonly load?: string;
}

const str = (v: unknown): string | undefined => (typeof v === 'string' && v !== '' ? v : undefined);

export function toLocalServer(value: unknown): LocalServer | undefined {
  if (typeof value !== 'object' || value === null) return undefined;
  const v = value as Record<string, unknown>;
  const [kind, baseUrl, addAs, start] = [str(v.kind), str(v.base_url), str(v.add_as), str(v.start)];
  if (kind === undefined || baseUrl === undefined || addAs === undefined || start === undefined) return undefined;
  return {
    kind,
    label: str(v.label) ?? kind,
    name: str(v.name) ?? kind,
    provider: str(v.provider),
    addAs,
    baseUrl,
    running: v.running === true,
    models: Array.isArray(v.models) ? v.models.filter((m): m is string => typeof m === 'string' && m !== '') : [],
    start,
    load: str(v.load),
  };
}

/** Plain words for a server that cannot be picked from yet; undefined when it
 *  is running and reports models. */
export function localStatus(s: LocalServer): string | undefined {
  const w = t().settings.localModels;
  if (!s.running) return w.notRunning(s.name, s.baseUrl, s.start);
  return s.models.length === 0 ? w.noModels(s.name, s.load) : undefined;
}

/** The config.set write: a server not in config is added whole (kind + URL,
 *  no key var: a server you run is keyless); a configured one moves its URL. */
export function localWrite(s: LocalServer, baseUrl: string): { path: string; value: unknown } {
  const url = baseUrl.trim();
  return s.provider === undefined
    ? { path: `providers.${s.addAs}`, value: { kind: s.kind, base_url: url } }
    : { path: `providers.${s.provider}.base_url`, value: url };
}

/** The provider picker's value for a server you run that is not added yet:
 *  never a provider name (those cannot contain ':'). */
export const ADD_LOCAL = 'local:';

/** Picker options for the servers you run that config does not hold yet, so
 *  each is choosable before anything is configured. */
export function addOptions(servers: readonly LocalServer[]): { value: string; label: string }[] {
  const w = t().settings.localModels;
  return servers
    .filter((s) => s.provider === undefined)
    .map((s) => ({ value: `${ADD_LOCAL}${s.kind}`, label: w.addOption(s.label) }));
}

/** The server you run behind a configured provider name, if it is one. */
export function serverFor(servers: readonly LocalServer[], provider: string): LocalServer | undefined {
  return servers.find((s) => s.provider === provider);
}

export function isBaseUrl(url: string): boolean {
  // Whole, and once: a pasted one in the middle of another is neither.
  return /^https?:\/\/[^\s/]+(?:\/[^\s/]+)*\/?$/.test(url.trim());
}
