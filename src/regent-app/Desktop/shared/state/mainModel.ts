'use client';
// The main model, and whether it can answer. One state for the pill, the status
// bar and the "no model yet" guide: each asked for itself, and none noticed that
// the model had no key.
import { useEffect } from 'react';
import { deaconRequest, isTauri } from '@/shared/infrastructure/rpc/client';
import { subscribe } from '@/shared/state/deaconBus';
import { createStore, useStore } from '@/shared/state/store';

export interface MainModel {
  readonly model?: string;
  /** Has what it needs to answer, such as its key. An older engine doesn't say. */
  readonly ready?: boolean;
  /** Somebody picked it; else it is only the built-in one. */
  readonly chosen?: boolean;
}

const store = createStore<MainModel>({});
let following = false;

export async function refreshMainModel(): Promise<void> {
  if (!isTauri()) return;
  const r = await deaconRequest<MainModel>('model.get', {});
  if (!r.ok || typeof r.value?.model !== 'string') return;
  const { model, ready, chosen } = r.value;
  store.setState({ model: model === '' ? undefined : model, ready, chosen });
}

export function useMainModel(): MainModel {
  const main = useStore(store, (s) => s);
  useEffect(() => {
    void refreshMainModel();
    if (following || !isTauri()) return;
    following = true;
    subscribe({ method: 'model.changed' }, () => void refreshMainModel());
  }, []);
  // A key added in Settings changes nothing here but this.
  const waits = main.ready === false;
  useEffect(() => {
    if (!waits) return;
    const look = () => void refreshMainModel();
    window.addEventListener('focusin', look);
    return () => window.removeEventListener('focusin', look);
  }, [waits]);
  return main;
}

/** No model yet: what stands there is the built-in name, which nobody chose. */
export const unchosen = (main: MainModel): boolean => main.ready === false && main.chosen === false;

export const noModelYet = (): boolean => unchosen(store.getState());

/** Whoever adds their first provider gets its first model, for there is none
 * that can answer. A model they chose themselves stays. */
export async function startWith(provider: string): Promise<void> {
  await refreshMainModel();
  if (!unchosen(store.getState())) return;
  const list = await deaconRequest<{ id: string }[]>('model.list', {});
  const first = list.ok && Array.isArray(list.value) ? list.value.find((m) => m.id.startsWith(`${provider}/`)) : undefined;
  if (first !== undefined) await deaconRequest('model.set', { model: first.id });
  await refreshMainModel();
}
