'use client';
// Every tool an agent on the board can be given, for the search in its form.
import { useEffect, useState } from 'react';
import { deaconRead } from '@/shared/infrastructure/rpc/client';
import type { AgentTool } from '../domain/tools';

type Row = { name?: unknown; description?: unknown; enabled?: unknown };

export function useAgentTools(): readonly AgentTool[] {
  const [tools, setTools] = useState<readonly AgentTool[]>([]);
  useEffect(
    () =>
      deaconRead<unknown>('tools.list', { for: 'agents' }, (r) => {
        // Without an answer the groups still work; there is just no search.
        if (!r.ok || !Array.isArray(r.value)) return;
        setTools(
          (r.value as Row[])
            .filter((tool) => typeof tool.name === 'string')
            .map((tool) => ({ name: String(tool.name), about: String(tool.description ?? ''), off: tool.enabled === false }))
            .sort((a, b) => a.name.localeCompare(b.name)),
        );
      }),
    [],
  );
  return tools;
}
