'use client';
// The profile you talk to, for the name at the top left. Switched on the
// Profiles page or in the terminal, so it is asked again with every page.
import { useEffect, useState } from 'react';
import { usePathname } from '@/shared/infrastructure/router/adapter';
import { deaconRead } from '@/shared/infrastructure/rpc/client';

export const MAIN_PROFILE = 'default';

export function useWho(): string {
  const [who, setWho] = useState(MAIN_PROFILE);
  const page = usePathname();
  useEffect(
    () =>
      deaconRead<{ active?: string }>('profile.list', {}, (r) => {
        if (r.ok && typeof r.value?.active === 'string') setWho(r.value.active);
      }),
    [page],
  );
  return who;
}
