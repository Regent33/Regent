'use client';
// LLM provider API keys — env.list reports the keys (name/label/set-state and a
// masked preview; the raw value is NEVER returned). env.set stores a value and
// returns its masked form; env.unset removes it. Writes are optimistic and
// re-sync from env.list on any error; failures surface verbatim.
import { useCallback, useEffect, useState } from 'react';
import { deaconRead, deaconRequest, isTauri } from '@/shared/infrastructure/rpc/client';
import { type KeyHint, toKeyHint } from '@/features/settings/domain/keyHint';

export type KeyGroup =
  | 'llm'
  | 'local'
  | 'messaging'
  | 'search'
  | 'speech'
  | 'vision'
  | 'image'
  | 'video'
  | 'integrations'
  | 'gatekeeper';
export type ApiKeySectionGroup = Exclude<KeyGroup, 'messaging'>;

const GROUPS: readonly KeyGroup[] = [
  'llm',
  'local',
  'messaging',
  'search',
  'speech',
  'vision',
  'image',
  'video',
  'integrations',
  'gatekeeper',
];
// `visibleApiKeys` filters to exactly this list, so a group the deacon emits
// and this array omits is a row that silently disappears from the page — which
// is how the media rows went missing in the first place.
// In order of need: what Regent can't answer without, what it uses every day,
// then extras.
export const API_KEY_GROUPS: readonly ApiKeySectionGroup[] = [
  'llm',
  'vision',
  'speech',
  'search',
  'local',
  'image',
  'video',
  'integrations',
  'gatekeeper',
];

export interface EnvKey {
  readonly name: string;
  readonly label: string;
  readonly set: boolean;
  readonly masked?: string;
  // Which collapsible section the row belongs to. Missing/unknown (an older
  // deacon that predates grouping) falls back to 'llm' — one flat list.
  readonly group: KeyGroup;
  /** What the key looks like and where to get it (model provider keys). */
  readonly hint?: KeyHint;
}

/** Plans that are paid by the month and come with a key of their own. */
const PLAN_KEYS = new Set(['OPENCODE_API_KEY', 'ALIBABA_TOKEN_PLAN_API_KEY', 'XIAOMI_API_KEY', 'STEPFUN_API_KEY']);
export const isPlanKey = (name: string): boolean => PLAN_KEYS.has(name.replace(/_\d+$/, ''));

export function visibleApiKeys(keys: readonly EnvKey[]): readonly EnvKey[] {
  return keys.filter((key) => API_KEY_GROUPS.includes(key.group as ApiKeySectionGroup));
}

/** Keys you have come before ones you don't. Applied when the list loads, so
 * a row never jumps away while you save it. */
export function savedFirst(keys: readonly EnvKey[]): readonly EnvKey[] {
  return [...keys].sort((a, b) => Number(b.set) - Number(a.set));
}

export interface ApiKeysState {
  readonly keys: readonly EnvKey[];
  readonly loading: boolean;
  /** The list itself could not be read. */
  readonly error?: string;
  /** Saving or removing one key failed. The list is still there. */
  readonly failed?: string;
  readonly savingName?: string;
  readonly save: (name: string, value: string) => void;
  readonly remove: (name: string) => void;
  /** Swap numbered slot N into the base var — "which key is active". */
  readonly activate: (name: string, slot: number) => void;
  /** Re-read env.list (after a key moved between vars). */
  readonly refresh: () => void;
}

export function toKey(value: unknown): EnvKey | undefined {
  if (typeof value !== 'object' || value === null) return undefined;
  const v = value as Record<string, unknown>;
  const name = typeof v.name === 'string' ? v.name : undefined;
  if (name === undefined) return undefined;
  const group = GROUPS.find((g) => g === v.group) ?? 'llm';
  return {
    name,
    label: typeof v.label === 'string' ? v.label : name,
    set: v.set === true,
    masked: typeof v.masked === 'string' ? v.masked : undefined,
    group,
    hint: toKeyHint(v.hint),
  };
}

export function useApiKeys(): ApiKeysState {
  const [keys, setKeys] = useState<readonly EnvKey[]>([]);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string>();
  const [failed, setFailed] = useState<string>();
  const [savingName, setSavingName] = useState<string>();
  const [reload, setReload] = useState(0);

  useEffect(() => {
    if (!isTauri()) {
      setLoading(false);
      return;
    }
    return deaconRead('env.list', {}, (result) => {
      if (!result.ok) {
        setError(result.error.message);
        setLoading(false);
        return;
      }
      const v = (result.value ?? {}) as Record<string, unknown>;
      const list = Array.isArray(v.keys) ? v.keys : [];
      setKeys(savedFirst(list.map(toKey).filter((k): k is EnvKey => k !== undefined)));
      setError(undefined);
      setLoading(false);
    });
  }, [reload]);

  const refetch = useCallback(() => setReload((n) => n + 1), []);

  const save = useCallback(
    (name: string, value: string) => {
      setSavingName(name);
      setFailed(undefined);
      void deaconRequest('env.set', { name, value }).then((result) => {
        setSavingName(undefined);
        if (!result.ok) {
          setFailed(result.error.message);
          refetch();
          return;
        }
        const v = result.value as Record<string, unknown>;
        const masked = typeof v.masked === 'string' ? v.masked : undefined;
        setKeys((prev) => {
          // A brand-new numbered slot ("Add key") isn't in the list yet —
          // refetch so the deacon supplies its label/group/position.
          if (!prev.some((k) => k.name === name)) {
            refetch();
            return prev;
          }
          return prev.map((k) => (k.name === name ? { ...k, set: true, masked } : k));
        });
      });
    },
    [refetch],
  );

  const remove = useCallback(
    (name: string) => {
      setSavingName(name);
      setFailed(undefined);
      // Optimistic — numbered slots vanish from the list entirely (env.list
      // only shows set slots); base rows flip to unset. Refetch rolls back.
      setKeys((prev) =>
        /_\d+$/.test(name)
          ? prev.filter((k) => k.name !== name)
          : prev.map((k) => (k.name === name ? { ...k, set: false, masked: undefined } : k)),
      );
      void deaconRequest('env.unset', { name }).then((result) => {
        setSavingName(undefined);
        if (!result.ok) {
          setFailed(result.error.message);
          refetch();
        }
      });
    },
    [refetch],
  );

  const activate = useCallback(
    (name: string, slot: number) => {
      setSavingName(name);
      setFailed(undefined);
      void deaconRequest('env.activate', { name, slot }).then((result) => {
        setSavingName(undefined);
        if (!result.ok) setFailed(result.error.message);
        refetch(); // masks changed on both rows — resync from the deacon
      });
    },
    [refetch],
  );

  return { keys, loading, error, failed, savingName, save, remove, activate, refresh: refetch };
}
