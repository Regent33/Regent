'use client';
// What a message does that is sent while Regent works: it interrupts him, or it
// waits. One setting for the App (`chat.while_busy`; the terminal has the same).
import { useEffect } from 'react';
import { deaconRequest, isTauri } from '@/shared/infrastructure/rpc/client';
import { useCurrentOverlay } from '@/shared/state/overlays';
import { createStore, useStore } from '@/shared/state/store';

export type WhileBusy = 'interrupt' | 'queue';

const store = createStore<{ mode: WhileBusy }>({ mode: 'interrupt' });

/** Read again whenever a pop-up closes: Settings may have changed it. */
export function useWhileBusy(): WhileBusy {
  const covered = useCurrentOverlay() !== null;
  useEffect(() => {
    if (covered || !isTauri()) return;
    void deaconRequest<{ chat?: { while_busy?: unknown } }>('config.get', {}).then((r) => {
      if (r.ok) store.setState({ mode: r.value?.chat?.while_busy === 'queue' ? 'queue' : 'interrupt' });
    });
  }, [covered]);
  return useStore(store, (s) => s.mode);
}

export function setWhileBusy(mode: WhileBusy): void {
  store.setState({ mode });
  void deaconRequest('config.set', { path: 'chat.while_busy', value: mode });
}
