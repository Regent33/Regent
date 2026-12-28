'use client';
// Whether Auto mode is on. It is set in Settings, so it is asked again whenever
// a pop-up closes.
import { useEffect, useState } from 'react';
import { deaconRequest, isTauri } from '@/shared/infrastructure/rpc/client';
import { useCurrentOverlay } from '@/shared/state/overlays';

export function useAutoMode(): boolean {
  const [on, setOn] = useState(false);
  const covered = useCurrentOverlay() !== null;
  useEffect(() => {
    if (covered || !isTauri()) return;
    let here = true;
    void deaconRequest<{ tools?: { auto_approve?: unknown } }>('config.get', {}).then((r) => {
      if (here && r.ok) setOn(r.value?.tools?.auto_approve === true);
    });
    return () => {
      here = false;
    };
  }, [covered]);
  return on;
}
