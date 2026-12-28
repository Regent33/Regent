'use client';
// Main models — the Primary + ordered Fallbacks chain the deacon runs chat
// through (config `agents_defaults`). Each entry is a {provider, model}; provider
// is a NAME from config.providers (carrying its base_url + key). Reads config.get
// once; writes the whole value via config.set, which holds from the next message.
import { useCallback, useEffect, useMemo, useState } from 'react';
import { deaconRead, deaconRequest, isTauri } from '@/shared/infrastructure/rpc/client';
import { t } from '@/shared/i18n/t';
import { subscribe } from '@/shared/state/deaconBus';

export interface ModelRef {
  readonly provider: string;
  readonly model: string;
  /** Pins this ref to a stored key slot (2..8; 1/undefined = the base key).
   *  Lets a fallback be the same provider+model on a different key. */
  readonly key_slot?: number;
}
export interface ProviderOption {
  readonly name: string;
  readonly models: readonly string[];
  /** The env var this provider reads its key from (config api_key_env). */
  readonly keyEnv?: string;
  /** Signed in to, not keyed: the owner's ChatGPT plan. */
  readonly plan?: boolean;
}

/** What a provider is called in a list. */
export const providerName = (p: ProviderOption): string => (p.plan === true ? t().settings.plans.name : p.name);

export interface KeySlot {
  readonly slot: number;
  readonly masked?: string;
}

export interface MainModelsState {
  readonly providers: readonly ProviderOption[];
  readonly primary?: ModelRef;
  readonly fallbacks: readonly ModelRef[];
  readonly loading: boolean;
  readonly error?: string;
  readonly note?: string;
  readonly setPrimary: (ref: ModelRef) => void;
  readonly setFallbacks: (refs: readonly ModelRef[]) => void;
  readonly refresh: () => void; // re-read config + catalogs (a provider was added)
  /** Stored key slots for a provider (slot 1 = active); >1 enables the picker. */
  readonly keySlotsFor: (provider: string) => readonly KeySlot[];
  /** Swap numbered slot N into the provider's active key (env.activate). */
  readonly activateKey: (provider: string, slot: number) => void;
}

function toRef(v: unknown): ModelRef | undefined {
  if (typeof v !== 'object' || v === null) return undefined;
  const o = v as Record<string, unknown>;
  if (typeof o.provider !== 'string' || typeof o.model !== 'string') return undefined;
  return {
    provider: o.provider,
    model: o.model,
    ...(typeof o.key_slot === 'number' && o.key_slot > 1 ? { key_slot: o.key_slot } : {}),
  };
}

/** A ref with `slot` pinned — slot 1 (the base key) is the unpinned form, so
 *  it's omitted and the serialized config stays byte-identical to before. */
export function withKeySlot(ref: ModelRef, slot: number): ModelRef {
  const { key_slot: _drop, ...bare } = ref;
  return slot > 1 ? { ...bare, key_slot: slot } : bare;
}

interface EnvRow {
  readonly name: string;
  readonly set: boolean;
  readonly masked?: string;
}

/** Model lists per provider name, from `providers.models`. */
function toCatalog(raw: unknown): Record<string, readonly string[]> {
  if (typeof raw !== 'object' || raw === null) return {};
  const out: Record<string, readonly string[]> = {};
  for (const [name, models] of Object.entries(raw as Record<string, unknown>)) {
    if (Array.isArray(models)) {
      // Blanks render as an unpickable empty option (bug #9's poisoned-config
      // symptom) — drop them here too so older deacons stay clean.
      out[name] = models.filter((m): m is string => typeof m === 'string' && m.trim() !== '');
    }
  }
  return out;
}

export function useMainModels(): MainModelsState {
  const [configured, setConfigured] = useState<readonly ProviderOption[]>([]);
  const [catalog, setCatalog] = useState<Record<string, readonly string[]>>({});
  // The effective list per provider (its own `models:` first, then what its kind
  // offers); until it is there, or with an older engine, the config's own.
  const providers = useMemo(
    () => configured.map((p) => ({ ...p, models: catalog[p.name] ?? p.models })),
    [configured, catalog],
  );
  const [primary, setPrimaryState] = useState<ModelRef>();
  const [fallbacks, setFallbacksState] = useState<readonly ModelRef[]>([]);
  const [envKeys, setEnvKeys] = useState<readonly EnvRow[]>([]);
  const [envReload, setEnvReload] = useState(0);
  // Bumped after a successful write: the deacon may have adopted a custom
  // model into providers.<name>.models, so the catalogs need a refetch for
  // the dropdown to offer it right away.
  const [cfgReload, setCfgReload] = useState(0);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string>();
  const [note, setNote] = useState<string>();

  // A model picked ANYWHERE (composer pill, status-bar menu) persists as the
  // primary and fires `model.changed` — refetch so this page shows it live.
  useEffect(() => {
    if (!isTauri()) return;
    return subscribe({ method: 'model.changed' }, () => setCfgReload((n) => n + 1));
  }, []);

  // Stored key rows — which slots exist per env var (masked only, no values).
  useEffect(() => {
    if (!isTauri()) return;
    return deaconRead('env.list', {}, (r) => {
      if (!r.ok) return;
      const v = (r.value ?? {}) as Record<string, unknown>;
      const list = Array.isArray(v.keys) ? v.keys : [];
      setEnvKeys(
        list.flatMap((row) => {
          const o = row as Record<string, unknown>;
          return typeof o.name === 'string'
            ? [{ name: o.name, set: o.set === true, masked: typeof o.masked === 'string' ? o.masked : undefined }]
            : [];
        }),
      );
    });
  }, [envReload]);

  useEffect(() => {
    if (!isTauri()) {
      setLoading(false);
      return;
    }
    // The lists of models follow: servers on this computer are asked for them,
    // and the page need not wait for one that doesn't answer.
    const stopCatalog = deaconRead('providers.models', {}, (r) => setCatalog(r.ok ? toCatalog(r.value) : {}));
    const stopConfig = deaconRead<Record<string, unknown>>('config.get', {}, (r) => {
      if (!r.ok) {
        setError(r.error.message);
        setLoading(false);
        return;
      }
      const cfg = r.value;
      const map = (cfg.providers ?? {}) as Record<string, { models?: unknown; api_key_env?: unknown; kind?: unknown }>;
      setConfigured(
        Object.entries(map).map(([name, spec]) => ({
          name,
          models: Array.isArray(spec?.models)
            ? spec.models.filter((m): m is string => typeof m === 'string' && m.trim() !== '')
            : [],
          plan: spec?.kind === 'chatgpt',
          keyEnv: typeof spec?.api_key_env === 'string' ? spec.api_key_env : undefined,
        })),
      );
      const ad = (cfg.agents_defaults ?? {}) as Record<string, unknown>;
      const primaryRef = toRef(ad.primary);
      setPrimaryState(primaryRef);
      // Drop refs equal to the primary and exact (provider, model, slot)
      // repeats — a config written before dedupe shipped can carry them, and
      // the chain gains nothing from the same ref twice. Cleaned here so the
      // UI never shows them; the next edit persists the cleaned list.
      const sameRef = (a: ModelRef, b: ModelRef) =>
        a.provider === b.provider && a.model === b.model && (a.key_slot ?? 1) === (b.key_slot ?? 1);
      const raw = Array.isArray(ad.fallbacks)
        ? ad.fallbacks.map(toRef).filter((x): x is ModelRef => x !== undefined)
        : [];
      setFallbacksState(
        raw.filter(
          (r, i) =>
            (primaryRef === undefined || !sameRef(r, primaryRef)) &&
            !raw.slice(0, i).some((p) => sameRef(p, r)),
        ),
      );
      setLoading(false);
    });
    return () => {
      stopCatalog();
      stopConfig();
    };
  }, [cfgReload]);

  const write = useCallback((path: string, value: unknown, apply: () => void) => {
    apply(); // optimistic
    void deaconRequest('config.set', { path, value }).then((r) => {
      if (!r.ok) setError(r.error.message);
      else {
        setNote(t().settings.saved);
        setCfgReload((n) => n + 1); // pick up an adopted custom model
      }
    });
  }, []);

  const setPrimary = useCallback(
    (ref: ModelRef) => write('agents_defaults.primary', ref, () => setPrimaryState(ref)),
    [write],
  );
  const setFallbacks = useCallback(
    (refs: readonly ModelRef[]) =>
      write('agents_defaults.fallbacks', refs, () => setFallbacksState(refs)),
    [write],
  );

  const refresh = useCallback(() => setCfgReload((n) => n + 1), []);
  const keySlotsFor = useCallback(
    (provider: string): readonly KeySlot[] => {
      const base = providers.find((p) => p.name === provider)?.keyEnv;
      if (base === undefined) return [];
      const slots: KeySlot[] = [{ slot: 1, masked: envKeys.find((k) => k.name === base)?.masked }];
      for (const k of envKeys) {
        const m = new RegExp(`^${base}_(\\d+)$`).exec(k.name);
        if (m !== null && k.set) slots.push({ slot: Number(m[1]), masked: k.masked });
      }
      return slots.sort((a, b) => a.slot - b.slot);
    },
    [providers, envKeys],
  );

  const activateKey = useCallback((provider: string, slot: number) => {
    const base = providers.find((p) => p.name === provider)?.keyEnv;
    if (base === undefined) return;
    void deaconRequest('env.activate', { name: base, slot }).then((r) => {
      if (!r.ok) setError(r.error.message);
      else setNote(t().settings.saved);
      setEnvReload((n) => n + 1); // masks moved between slots — resync
    });
  }, [providers]);

  return {
    providers,
    primary,
    fallbacks,
    loading,
    error,
    note,
    setPrimary,
    setFallbacks,
    refresh,
    keySlotsFor,
    activateKey,
  };
}
