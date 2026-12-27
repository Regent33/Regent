'use client';
// The apps kept out of everything Regent sees (`tools.hidden_apps`), and the
// ones open now, so a name can be picked instead of guessed. A change goes
// through `config.set`; the list is then read back, never assumed.
import { useCallback, useEffect, useState } from 'react';
import { deaconRequest, isTauri } from '@/shared/infrastructure/rpc/client';

export interface HiddenApps {
  /** Off Windows an app can't be hidden: Regent then takes no picture. */
  readonly supported: boolean;
  readonly apps: readonly string[];
  readonly open: readonly { readonly name: string; readonly hidden: boolean }[];
}

export function useHiddenApps() {
  const [state, setState] = useState<HiddenApps>();
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string>();

  const read = useCallback(async () => {
    const result = await deaconRequest('screen.hidden', {});
    if (result.ok) setState(result.value as HiddenApps);
    else setError(result.error.message);
  }, []);

  useEffect(() => {
    if (isTauri()) void read();
  }, [read]);

  async function save(apps: readonly string[]): Promise<void> {
    setBusy(true);
    setError(undefined);
    const result = await deaconRequest('config.set', { path: 'tools.hidden_apps', value: apps });
    if (!result.ok) setError(result.error.message);
    await read();
    setBusy(false);
  }

  return {
    state,
    busy,
    error,
    refresh: () => void read(),
    hide: (name: string) => state && void save([...state.apps, name]),
    unhide: (name: string) => state && void save(state.apps.filter((app) => app !== name)),
  };
}
