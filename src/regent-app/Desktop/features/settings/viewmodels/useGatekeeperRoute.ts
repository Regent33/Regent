'use client';
// Settings → Gatekeeper, where Jev runs: which route answers, on which model,
// at which host, and a "Test connection" with a canned request. Every write
// goes through gatekeeper.set, so the deacon's validation is the only gate; its
// refusal is shown verbatim. Mode and consent are useGatekeeper's.
import { useCallback, useEffect, useState } from 'react';
import { deaconRead, deaconRequest } from '@/shared/infrastructure/rpc/client';
import { t } from '@/shared/i18n/t';

export type RouteKind = 'openrouter' | 'typesafe' | 'local';

export interface RouteRow {
  readonly kind: RouteKind;
  readonly model: string;
  readonly base_url: string;
  readonly default_base_url: string;
  readonly has_key: boolean;
  /** Suggested ids; for `local`, the models installed on this computer. */
  readonly model_options: readonly string[];
  /** `local` only: whether a model server answers there. */
  readonly running?: boolean;
}

export interface GatekeeperRouteStatus {
  readonly backends: readonly RouteRow[];
  readonly warnings: readonly string[];
  /** Why config.yaml's section failed validation; the layer then runs off. */
  readonly invalid?: string | null;
}

export interface TestOutcome {
  readonly ok: boolean;
  readonly backend?: string;
  readonly model_answered?: string;
  readonly latency_ms?: number;
  readonly cost_usd?: number;
  readonly reason?: string;
  readonly detail?: string | null;
}

export interface GatekeeperRouteState {
  readonly status?: GatekeeperRouteStatus;
  readonly error?: string;
  readonly busy: boolean;
  /** A connection test is out (up to ~8 s); the row says so meanwhile. */
  readonly testing: boolean;
  readonly test?: TestOutcome;
  readonly setRoute: (primary: RouteKind, standby: RouteKind | 'none') => void;
  readonly setModel: (kind: RouteKind, model: string) => void;
  readonly setBaseUrl: (kind: RouteKind, url: string) => void;
  readonly runTest: (kind?: RouteKind) => void;
}

/** The route's name as people know it. */
export function routeLabel(kind: string): string {
  if (kind === 'local') return t().settings.apiKeys.gatekeeper.local;
  return ({ openrouter: 'OpenRouter', typesafe: 'TypeSafe' } as Record<string, string>)[kind] ?? kind;
}

/** What still stands between the owner and this route working, if anything. */
export function routeNeeds(route: RouteRow): string | undefined {
  const s = t().settings.apiKeys.gatekeeper;
  if (route.kind !== 'local') return route.has_key ? undefined : s.noKey;
  if (route.running === false) return s.localStopped.replace('{url}', route.base_url || route.default_base_url);
  if (route.running && route.model_options.length === 0) return s.localNone;
  return route.model ? undefined : s.localPick;
}

/** One line for a test result: what answered and how fast, or what to fix. */
export function describeTest(r: TestOutcome): string {
  const s = t().settings.apiKeys.gatekeeper;
  if (r.ok) {
    const cost = r.cost_usd ? ` · $${r.cost_usd.toFixed(6)}` : '';
    return s.testOk
      .replace('{route}', routeLabel(r.backend ?? ''))
      .replace('{model}', r.model_answered ?? '')
      .replace('{ms}', String(r.latency_ms ?? 0))
      .concat(cost);
  }
  const hint = (s.reasons as Record<string, string>)[r.reason ?? ''];
  return hint ?? s.testFailed.replace('{why}', r.detail ?? r.reason ?? 'error');
}

/** `saved`: the page shows the same route elsewhere and reads it again. */
export function useGatekeeperRoute(saved?: () => void): GatekeeperRouteState {
  const [status, setStatus] = useState<GatekeeperRouteStatus>();
  const [error, setError] = useState<string>();
  const [busy, setBusy] = useState(false);
  const [testing, setTesting] = useState(false);
  const [test, setTest] = useState<TestOutcome>();

  const load = useCallback(async () => {
    const r = await deaconRequest<GatekeeperRouteStatus>('gatekeeper.status', {});
    if (r.ok) setStatus(r.value);
    else setError(r.error.message);
  }, []);

  useEffect(
    () =>
      deaconRead<GatekeeperRouteStatus>('gatekeeper.status', {}, (r) =>
        r.ok ? setStatus(r.value) : setError(r.error.message),
      ),
    [],
  );

  const write = useCallback(
    (params: Record<string, unknown>) => {
      setBusy(true);
      setError(undefined);
      setTest(undefined);
      void deaconRequest('gatekeeper.set', params).then(async (r) => {
        if (!r.ok) setError(r.error.message);
        await load();
        saved?.();
        setBusy(false);
      });
    },
    [load, saved],
  );

  const runTest = useCallback((kind?: RouteKind) => {
    setBusy(true);
    setTesting(true);
    setTest(undefined);
    void deaconRequest<TestOutcome>('gatekeeper.test', kind ? { backend: kind } : {}).then((r) => {
      setTest(r.ok ? r.value : { ok: false, reason: 'error', detail: r.error.message });
      setTesting(false);
      setBusy(false);
    });
  }, []);

  return {
    status,
    error,
    busy,
    testing,
    test,
    setRoute: (primary, standby) => write({ primary, standby }),
    setModel: (kind, model) => write({ model: { backend: kind, value: model } }),
    setBaseUrl: (kind, url) => write({ base_url: { backend: kind, value: url || 'default' } }),
    runTest,
  };
}
