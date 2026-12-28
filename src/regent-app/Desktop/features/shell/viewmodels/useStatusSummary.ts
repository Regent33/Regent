'use client';
// Status-bar cron/agents counts — `cron.list` (enabled/total), `agents.list`
// (count) and `status.get` (active sessions + the earliest enabled cron's
// next run), refreshed on mount, every 10s, AND at each turn end — a turn may
// have created agents/cron jobs through the in-process `regent` tool, and the
// strip should show them immediately, not some seconds later. So does a job
// added, switched or removed on the Schedule page.
import { useEffect, useState } from 'react';
import { AGENTS_REFRESH_MS } from '@/app/config/refresh';
import { deaconRequest, isTauri, onRpcTraffic } from '@/shared/infrastructure/rpc/client';
import { watchQuery } from '@/shared/infrastructure/rpc/watchQuery';
import { subscribe } from '@/shared/state/deaconBus';

// The terminal and chats of another engine make jobs too: a minute was long
// enough to say "0/0" beside a page that listed two.
const REFRESH_MS = 10_000;

export interface StatusSummary {
  readonly cronEnabled?: number;
  readonly cronTotal?: number;
  readonly cronNextRunAt?: number;
  readonly agentsCount?: number;
  /** Their names, for their characters in the agents popover. */
  readonly agentNames?: readonly string[];
  readonly activeSessions?: number;
}

export function useStatusSummary(): StatusSummary {
  const [summary, setSummary] = useState<StatusSummary>({});

  useEffect(() => {
    if (!isTauri()) return;
    let alive = true;

    const refresh = () => {
      void deaconRequest('cron.list', {}).then((result) => {
        if (!alive || !result.ok) return;
        const list = Array.isArray(result.value) ? result.value : [];
        const enabled = list.filter(
          (j) => typeof j === 'object' && j !== null && (j as Record<string, unknown>).enabled === true,
        ).length;
        setSummary((prev) => ({ ...prev, cronEnabled: enabled, cronTotal: list.length }));
      });
      void deaconRequest('status.get', {}).then((result) => {
        if (!alive || !result.ok) return;
        const v = (result.value ?? {}) as Record<string, unknown>;
        const activeSessions = typeof v.active_sessions === 'number' ? v.active_sessions : undefined;
        const cron = typeof v.cron === 'object' && v.cron !== null ? (v.cron as Record<string, unknown>) : undefined;
        const cronNextRunAt = typeof cron?.next_run_at === 'number' ? cron.next_run_at : undefined;
        setSummary((prev) => ({ ...prev, activeSessions, cronNextRunAt }));
      });
    };

    refresh();
    const agents = watchQuery(() => deaconRequest('agents.list', {}), (result) => {
      if (!result.ok) return;
      const list: unknown[] = Array.isArray(result.value) ? result.value : [];
      const names = list.flatMap((a) => {
        const name = typeof a === 'object' && a !== null ? (a as Record<string, unknown>).name : undefined;
        return typeof name === 'string' ? [name] : [];
      });
      setSummary((prev) =>
        prev.agentsCount === list.length && prev.agentNames?.join('\n') === names.join('\n')
          ? prev
          : { ...prev, agentsCount: list.length, agentNames: names },
      );
    }, (reload) => subscribe({ method: 'agents.changed' }, reload), AGENTS_REFRESH_MS);
    const timer = setInterval(refresh, REFRESH_MS);
    const unsub = subscribe({ method: 'turn.complete' }, refresh);
    const unwatch = onRpcTraffic(({ method, ok }) => {
      if (ok && /^cron\.(?!list)/.test(method)) refresh();
    });
    return () => {
      alive = false;
      agents.close();
      clearInterval(timer);
      unsub();
      unwatch();
    };
  }, []);

  return summary;
}
