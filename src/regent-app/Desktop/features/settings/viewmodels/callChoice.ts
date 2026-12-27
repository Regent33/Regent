'use client';
// What the call's voice and its listening share: a hosted provider picked on
// the owner's own keys (up to 8 per provider), saved to .env through the
// deacon. Keys never reach this page, only their masked tails.
import { useCallback, useEffect, useState } from 'react';
import { deaconRequest } from '@/shared/infrastructure/rpc/client';
import { t } from '@/shared/i18n/t';
import type { EnvKey } from '@/features/settings/viewmodels/useApiKeys';
import type { KeySlot } from '@/features/settings/viewmodels/useMainModels';

export interface CallProvider {
  readonly id: string;
  readonly label: string;
  readonly models: readonly string[];
  readonly key_var: string | null;
  readonly has_key: boolean;
  readonly keys?: readonly KeySlot[];
  /** The day its maker switches it off (`2027-01-06`). */
  readonly ends?: string | null;
}

export interface CallChoiceStatus {
  readonly provider: string;
  readonly model: string;
  /** The key slot tried first (1 = the base key). */
  readonly key?: number;
  /** Whether a refused key hands the request to the next one. */
  readonly switch?: boolean;
  readonly providers: readonly CallProvider[];
}

const SLOTS = [1, 2, 3, 4, 5, 6, 7, 8] as const;
const slotVar = (base: string, slot: number) => (slot === 1 ? base : `${base}_${slot}`);

/** The provider's keys as API Keys rows: each one saved, or the empty first
 * slot to fill. */
export function keyRows(p: Pick<CallProvider, 'label' | 'key_var' | 'keys'>): EnvKey[] {
  if (p.key_var === null) return [];
  const label = (slot: number) =>
    t().settings.callVoice.keyRow.replace('{provider}', p.label).replace(' {n}', slot === 1 ? '' : ` ${slot}`);
  const keys = p.keys ?? [];
  if (keys.length === 0) return [{ name: p.key_var, label: label(1), set: false, group: 'speech' }];
  const base = p.key_var;
  return keys.map(({ slot, masked }) => ({
    name: slotVar(base, slot),
    label: label(slot),
    set: true,
    group: 'speech' as const,
    ...(masked !== undefined ? { masked } : {}),
  }));
}

/** Where "Add key" saves: the first empty slot, if any is left. */
export function nextKeyVar(p: Pick<CallProvider, 'key_var' | 'keys'>): string | undefined {
  if (p.key_var === null) return undefined;
  const used = new Set((p.keys ?? []).map((k) => k.slot));
  const free = SLOTS.find((n) => !used.has(n));
  return free === undefined ? undefined : slotVar(p.key_var, free);
}

/** The key in use: the chosen one, or the first saved one when the chosen
 * slot is empty (as the voice server does). */
export function keyInUse(status: { key?: number }, p: Pick<CallProvider, 'keys'>): number | undefined {
  const keys = p.keys ?? [];
  const chosen = status.key ?? 1;
  return keys.some((k) => k.slot === chosen) ? chosen : keys[0]?.slot;
}

/** The test's one line: how fast the hosted provider answered. */
export function testLine(label: string, ms: number): string {
  return t().settings.callVoice.testOk.replace('{provider}', label).replace('{ms}', String(ms));
}

/** One call choice's state and actions over its three RPCs. */
export function useCallChoice<S extends CallChoiceStatus>(rpc: { get: string; set: string; test: string }) {
  const [status, setStatus] = useState<S>();
  const [error, setError] = useState<string>();
  const [busy, setBusy] = useState(false);
  const [savingKey, setSavingKey] = useState<string>();
  const [test, setTest] = useState<{ ok: boolean; text: string }>();

  const provider = status?.providers.find((p) => p.id === status.provider);
  const hosted = provider !== undefined && provider.key_var !== null;

  const load = useCallback(async () => {
    const r = await deaconRequest<S>(rpc.get, {});
    if (r.ok) setStatus(r.value);
    else setError(r.error.message);
  }, [rpc.get]);

  useEffect(() => {
    void load();
  }, [load]);

  const set = (params: Record<string, string | number | boolean>) => {
    setBusy(true);
    setError(undefined);
    setTest(undefined);
    void deaconRequest(rpc.set, params).then(async (r) => {
      if (!r.ok) setError(r.error.message);
      await load();
      setBusy(false);
    });
  };

  /** env.set / env.unset: the same secrets store API Keys writes. */
  const writeKey = (method: 'env.set' | 'env.unset', params: Record<string, string>) => {
    setSavingKey(params.name);
    setError(undefined);
    setTest(undefined);
    void deaconRequest(method, params).then(async (r) => {
      if (!r.ok) setError(r.error.message);
      await load();
      setSavingKey(undefined);
    });
  };

  const runTest = () => {
    setBusy(true);
    setTest(undefined);
    void deaconRequest<{ ms: number }>(rpc.test, {}).then((r) => {
      const label = provider?.label ?? '';
      setTest(r.ok ? { ok: true, text: testLine(label, r.value.ms) } : { ok: false, text: r.error.message });
      setBusy(false);
    });
  };

  return {
    status,
    provider,
    hosted,
    error,
    setError,
    busy,
    savingKey,
    test,
    setProvider: (next: string) => set({ provider: next }),
    setModel: (model: string) => set({ model }),
    setKey: (slot: number) => set({ key: slot }),
    setSwitch: (on: boolean) => set({ switch: on }),
    set,
    saveKey: (name: string, value: string) => writeKey('env.set', { name, value }),
    removeKey: (name: string) => writeKey('env.unset', { name }),
    runTest,
  };
}

export type CallChoiceModel = ReturnType<typeof useCallChoice<CallChoiceStatus>>;
