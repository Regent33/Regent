'use client';
// When a chat turn started in this app makes a Create project, open it in
// the Create page. Mounted once by the app shell, which is where features are
// joined: the chat feature never knows Create exists.
import { useEffect, useRef } from 'react';
import { usePathname, useRouter } from '@/shared/infrastructure/router/adapter';
import { subscribe } from '@/shared/state/deaconBus';
import { useActiveSession } from '@/shared/state/activeSession';
import { autoOpenTarget } from '@/features/regent-create/domain/autoOpen';

export function useAutoOpenCreate(): void {
  const router = useRouter();
  const path = usePathname();
  const active = useActiveSession();
  const latest = useRef({ path, active });
  latest.current = { path, active };

  useEffect(
    () =>
      subscribe({ method: 'tool.complete' }, (event) => {
        const target = autoOpenTarget(event, latest.current.active, latest.current.path);
        if (target !== undefined) router.push(target);
      }),
    [router],
  );
}
