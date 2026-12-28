'use client';
// Servers you run on this PC, probed by the deacon (`providers.local`), never
// by the webview. `use` adds one to config (or moves its URL) through the
// validated config.set; nothing here touches a key, or a main model that was chosen.
import { useCallback, useEffect, useState } from 'react';
import { deaconRead, deaconRequest, isTauri } from '@/shared/infrastructure/rpc/client';
import { subscribe } from '@/shared/state/deaconBus';
import { startWith } from '@/shared/state/mainModel';
import { type LocalServer, localWrite, toLocalServer } from '@/features/settings/domain/localServers';

export interface LocalServersState {
  readonly servers: readonly LocalServer[];
  readonly loading: boolean;
  readonly error?: string;
  /** Kind whose write is in flight. */
  readonly saving?: string;
  readonly refresh: () => void;
  /** Add the server at `baseUrl` (or move a configured one there). Resolves
   *  true once config holds it. */
  readonly use: (server: LocalServer, baseUrl: string) => Promise<boolean>;
  /** Take an added one away again. The engine refuses while it is in use. */
  readonly remove: (server: LocalServer) => Promise<void>;
}

export function useLocalServers(): LocalServersState {
  const [servers, setServers] = useState<readonly LocalServer[]>([]);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string>();
  const [saving, setSaving] = useState<string>();
  const [reload, setReload] = useState(0);
  const refresh = useCallback(() => setReload((n) => n + 1), []);

  // A main model picked elsewhere may have added or moved a server.
  useEffect(() => {
    if (!isTauri()) return;
    return subscribe({ method: 'model.changed' }, refresh);
  }, [refresh]);

  useEffect(() => {
    if (!isTauri()) {
      setLoading(false);
      return;
    }
    return deaconRead('providers.local', {}, (r) => {
      // An older deacon lacks the op: no rows here, and the status bar's
      // "Engine out of date" badge names it (rpc/engineGap.ts).
      const rows = r.ok && Array.isArray(r.value) ? r.value : [];
      setServers(rows.map(toLocalServer).filter((s): s is LocalServer => s !== undefined));
      setLoading(false);
    });
  }, [reload]);

  const use = useCallback(
    async (server: LocalServer, baseUrl: string): Promise<boolean> => {
      setSaving(server.kind);
      setError(undefined);
      const r = await deaconRequest('config.set', localWrite(server, baseUrl));
      setSaving(undefined);
      if (!r.ok) {
        setError(r.error.message);
        return false;
      }
      void startWith(server.provider ?? server.addAs);
      refresh();
      return true;
    },
    [refresh],
  );

  const remove = useCallback(
    async (server: LocalServer): Promise<void> => {
      setSaving(server.kind);
      setError(undefined);
      const r = await deaconRequest('providers.remove', { name: server.provider });
      setSaving(undefined);
      if (!r.ok) setError(r.error.message);
      refresh();
    },
    [refresh],
  );

  return { servers, loading, error, saving, refresh, use, remove };
}
