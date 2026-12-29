'use client';
// Settings → Gatekeeper: what Jev may do, is it healthy, what did it just
// decide. Watch (shadow) asks and records; On also loads the tools Jev says a
// question needs. Either is one write with consent, which the deacon requires
// for any mode but off. The CLI's `regent gatekeeper` writes the same setting.
import { useCallback, useEffect, useState } from 'react';
import { deaconRead, deaconRequest } from '@/shared/infrastructure/rpc/client';
import { placeLanguage, t } from '@/shared/i18n/t';

export type JevMode = 'off' | 'shadow' | 'on';

export interface GatekeeperStatus {
  readonly mode: JevMode;
  /** Absent from a deacon older than the calls switch. */
  readonly decisions?: { readonly turn_setup?: { readonly calls?: boolean } };
  readonly consent: boolean;
  readonly kill_switch: boolean;
  readonly backends: readonly { kind: string; model: string; has_key: boolean; breaker?: string | null }[];
  readonly spent_today_usd: number;
  readonly daily_budget_usd: number;
  readonly model_drift?: string | null;
  readonly today: { decisions: number; fallbacks: number; p50_ms?: number | null; p95_ms?: number | null };
  readonly warnings: readonly string[];
  readonly invalid?: string | null;
  readonly consent_notice: string;
}

export interface Decision {
  readonly id: number;
  readonly ts: number;
  readonly kind: string;
  readonly action?: string | null;
  readonly fallback?: string | null;
  readonly latency_ms?: number | null;
  readonly model_answered?: string | null;
}

/** One recent decision as a line: what it was, what Jev said, how fast. */
export function decisionLine(d: Decision): string {
  const when = new Date(d.ts * 1000).toLocaleTimeString(placeLanguage(), { hour: '2-digit', minute: '2-digit' });
  const s = t().settings.gatekeeper;
  const fell = d.fallback === 'late' ? s.late : s.fellBack.replace('{why}', d.fallback ?? '');
  const said = d.fallback ? fell : (d.action ?? s.answered);
  const ms = d.latency_ms == null ? '' : ` · ${d.latency_ms} ms`;
  return `${when} ${d.kind.replace(/_/g, ' ')} → ${said}${ms}`;
}

/** Today in one line: decisions, fallbacks, speed and spend. */
export function todayLine(s: GatekeeperStatus): string {
  const copy = t().settings.gatekeeper;
  const day = s.today;
  const speed = day.p50_ms == null ? '' : copy.typically.replace('{ms}', String(day.p50_ms));
  const spend = copy.spent.replace('{spent}', () => `$${s.spent_today_usd.toFixed(4)}`).replace('{budget}', () => `$${s.daily_budget_usd.toFixed(2)}`);
  return copy.todayLine
    .replace('{decisions}', String(day.decisions))
    .replace('{fallbacks}', String(day.fallbacks))
    .replace('{speed}', speed)
    .replace('{spend}', () => spend);
}

/** Every route is a model on this computer, so nothing leaves it. */
export const staysHere = (status: GatekeeperStatus | undefined): boolean =>
  status !== undefined && status.backends.length > 0 && status.backends.every((b) => b.kind === 'local');

export function useGatekeeper() {
  const [status, setStatus] = useState<GatekeeperStatus>();
  const [recent, setRecent] = useState<readonly Decision[]>([]);
  const [error, setError] = useState<string>();
  const [busy, setBusy] = useState(false);

  const load = useCallback(async () => {
    const r = await deaconRequest<GatekeeperStatus>('gatekeeper.status', {});
    if (!r.ok) return setError(r.error.message);
    setStatus(r.value);
    const ledger = await deaconRequest<{ decisions: Decision[] }>('gatekeeper.ledger', { limit: 5 });
    if (ledger.ok) setRecent(ledger.value.decisions);
  }, []);

  useEffect(() => {
    const status = deaconRead<GatekeeperStatus>('gatekeeper.status', {}, (r) =>
      r.ok ? setStatus(r.value) : setError(r.error.message),
    );
    const ledger = deaconRead<{ decisions: Decision[] }>('gatekeeper.ledger', { limit: 5 }, (r) => {
      if (r.ok) setRecent(r.value.decisions);
    });
    return () => {
      status();
      ledger();
    };
  }, []);

  const write = (params: Record<string, unknown>) => {
    setBusy(true);
    setError(undefined);
    void deaconRequest('gatekeeper.set', params).then(async (r) => {
      if (!r.ok) setError(r.error.message);
      await load();
      setBusy(false);
    });
  };

  return {
    status,
    recent,
    error,
    busy,
    refresh: () => void load(),
    calls: status?.decisions?.turn_setup?.calls === true,
    /** Any mode but off carries the consent the notice asked for, unless there
     * was nothing to ask: an online route may not use a yes nobody gave. */
    setMode: (mode: JevMode) => write(mode === 'off' || staysHere(status) ? { mode } : { mode, consent: true }),
    setCalls: (on: boolean) => write({ turn_setup_calls: on }),
  };
}
