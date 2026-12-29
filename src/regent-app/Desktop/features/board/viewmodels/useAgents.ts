'use client';
// The agents (`agents.*`): list, save, remove. Errors surface verbatim; a save
// reads the list again, so the page shows what is stored and not the draft.
import { useCallback, useEffect, useRef, useState } from 'react';
import { AGENTS_REFRESH_MS } from '@/app/config/refresh';
import { deaconRequest, isTauri } from '@/shared/infrastructure/rpc/client';
import { recall, remember } from '@/shared/infrastructure/rpc/remembered';
import { watchQuery } from '@/shared/infrastructure/rpc/watchQuery';
import { subscribe } from '@/shared/state/deaconBus';

import type { AgentDef } from '../domain/agentEditor';
export type { AgentDef } from '../domain/agentEditor';

export interface AgentsState {
  readonly agents: readonly AgentDef[];
  readonly loading: boolean;
  readonly error?: string;
  readonly saving: boolean;
  readonly save: (a: AgentDef) => Promise<boolean>;
  readonly remove: (name: string) => Promise<boolean>;
  readonly reload: () => void;
}

export function useAgents(): AgentsState {
  const [before] = useState(() => recall('agents.list', {})?.value as readonly AgentDef[] | undefined);
  const [agents, setAgents] = useState<readonly AgentDef[]>(before ?? []);
  const [loading, setLoading] = useState(before === undefined);
  const [readError, setReadError] = useState<string>();
  const [actionError, setActionError] = useState<string>();
  const [saving, setSaving] = useState(false);
  const feed = useRef<{ refresh: () => void } | null>(null);

  const reload = useCallback(() => feed.current?.refresh(), []);

  useEffect(() => {
    if (!isTauri()) {
      setLoading(false);
      return;
    }
    const query = watchQuery(() => deaconRequest<AgentDef[]>('agents.list', {}), (r) => {
      if (r.ok) {
        remember('agents.list', {}, r.value);
        setAgents((current) => JSON.stringify(current) === JSON.stringify(r.value) ? current : r.value);
        setReadError(undefined);
      } else {
        setReadError(r.error.message);
      }
      setLoading(false);
    }, (refresh) => subscribe({ method: 'agents.changed' }, refresh), AGENTS_REFRESH_MS);
    feed.current = query;
    return () => { feed.current = null; query.close(); };
  }, []);

  const save = useCallback(
    async (a: AgentDef): Promise<boolean> => {
      setSaving(true);
      const r = await deaconRequest('agents.set', {
        name: a.name,
        description: a.description,
        system_prompt: a.system_prompt,
        model: a.model ?? '',
        tools: a.tools ?? '',
        // Its form doesn't carry the two memory switches: left out, they stay.
        ...(a.learns === undefined ? {} : { learns: a.learns }),
        ...(a.reads_owner === undefined ? {} : { reads_owner: a.reads_owner }),
      });
      setSaving(false);
      if (!r.ok) {
        setActionError(r.error.message);
        return false;
      }
      setActionError(undefined);
      reload();
      return true;
    },
    [reload],
  );

  const remove = useCallback(
    async (name: string): Promise<boolean> => {
      setSaving(true);
      const r = await deaconRequest('agents.remove', { name });
      setSaving(false);
      if (!r.ok) {
        setActionError(r.error.message);
        return false;
      }
      setActionError(undefined);
      reload();
      return true;
    },
    [reload],
  );

  return { agents, loading, error: actionError ?? readError, saving, save, remove, reload };
}
