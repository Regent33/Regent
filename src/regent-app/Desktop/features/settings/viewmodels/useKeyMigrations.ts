'use client';
// Keys stored under a generic var (REGENT_API_KEY, …) that a provider used to
// fall back to. `keys.migrations` lists the pairs (var names only, never
// values); `keys.move` copies one on the owner's click. Failures show verbatim.
import { useCallback, useEffect, useState } from 'react';
import { deaconRequest, isTauri } from '@/shared/infrastructure/rpc/client';

export interface KeyMigration {
  readonly from: string;
  readonly to: string;
  /** The provider's wire name; absent when the deacon did not say. */
  readonly provider?: string | undefined;
  readonly reason: string;
  /** The key is shared: setting `to` alone changes nothing until Move points the provider at it. Absent = false. */
  readonly rebind?: boolean;
}

export function parseMigrations(value: unknown): readonly KeyMigration[] {
  if (!Array.isArray(value)) return [];
  const rows: KeyMigration[] = [];
  for (const item of value) {
    if (typeof item !== 'object' || item === null) continue;
    const v = item as Record<string, unknown>;
    if (typeof v.from !== 'string' || typeof v.to !== 'string') continue;
    const provider = typeof v.provider === 'string' ? v.provider : undefined;
    rows.push({
      from: v.from,
      to: v.to,
      ...(provider !== undefined && { provider }),
      reason: typeof v.reason === 'string' ? v.reason : `move ${v.from} to ${v.to}`,
      ...(v.rebind === true && { rebind: true }),
    });
  }
  return rows;
}

export interface KeyMigrationsState {
  readonly entries: readonly KeyMigration[];
  readonly moving?: string;
  readonly error?: string;
  readonly move: (entry: KeyMigration) => void;
}

/** `onMoved` re-syncs the key list, whose masks changed. */
export function useKeyMigrations(onMoved: () => void): KeyMigrationsState {
  const [entries, setEntries] = useState<readonly KeyMigration[]>([]);
  const [moving, setMoving] = useState<string>();
  const [error, setError] = useState<string>();
  const [reload, setReload] = useState(0);

  useEffect(() => {
    if (!isTauri()) return;
    let alive = true;
    // An older deacon has no such method: no banner, no error.
    void deaconRequest('keys.migrations', {}).then((result) => {
      if (alive) setEntries(result.ok ? parseMigrations(result.value) : []);
    });
    return () => {
      alive = false;
    };
  }, [reload]);

  const move = useCallback(
    (entry: KeyMigration) => {
      setMoving(`${entry.from}>${entry.to}`);
      setError(undefined);
      void deaconRequest('keys.move', { from: entry.from, to: entry.to }).then((result) => {
        setMoving(undefined);
        if (!result.ok) setError(result.error.message);
        setReload((n) => n + 1);
        onMoved();
      });
    },
    [onMoved],
  );

  return { entries, moving, error, move };
}
