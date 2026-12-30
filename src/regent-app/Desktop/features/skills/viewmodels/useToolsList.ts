'use client';
// Tools list — tools.list (admin_ops.rs::tools_list) returns the full
// session tool catalog: {name, description, toolset, enabled}. `enabled` is
// false when the tool's name is in config `tools.disabled`.
import { useCallback, useEffect, useState } from 'react';
import { deaconRead, deaconRequest, isTauri } from '@/shared/infrastructure/rpc/client';

export interface ToolRow {
  readonly name: string;
  readonly description?: string;
  readonly toolset?: string;
  readonly enabled: boolean;
}

export interface ToolsListState {
  readonly tools: readonly ToolRow[];
  readonly loading: boolean;
  readonly error?: string;
  readonly setEnabled: (name: string, on: boolean) => void;
}

function toRow(value: unknown): ToolRow | undefined {
  if (typeof value !== 'object' || value === null) return undefined;
  const v = value as Record<string, unknown>;
  const name = typeof v.name === 'string' ? v.name : undefined;
  if (name === undefined) return undefined;
  return {
    name,
    description: typeof v.description === 'string' ? v.description : undefined,
    toolset: typeof v.toolset === 'string' ? v.toolset : undefined,
    enabled: v.enabled !== false,
  };
}

export function useToolsList(): ToolsListState {
  const [state, setState] = useState<Omit<ToolsListState, 'setEnabled'>>({ tools: [], loading: true });

  const setEnabled = useCallback((name: string, on: boolean) => {
    const show = (enabled: boolean, error?: string) =>
      setState((now) => ({ ...now, error, tools: now.tools.map((tool) => (tool.name === name ? { ...tool, enabled } : tool)) }));
    show(on);
    void (async () => {
      // Read right before it is written: the terminal changes the same list.
      const config = await deaconRequest<{ tools?: { disabled?: string[] } }>('config.get', {});
      const others = (config.ok ? (config.value?.tools?.disabled ?? []) : []).filter((other) => other !== name);
      const saved = config.ok ? await deaconRequest('config.set', { path: 'tools.disabled', value: on ? others : [...others, name] }) : config;
      if (!saved.ok) show(!on, saved.error.message);
    })();
  }, []);

  useEffect(() => {
    if (!isTauri()) {
      setState({ tools: [], loading: false });
      return;
    }
    return deaconRead('tools.list', {}, (result) => {
      if (!result.ok) {
        setState({ tools: [], loading: false, error: result.error.message });
        return;
      }
      const list = Array.isArray(result.value) ? result.value : [];
      setState({ tools: list.map(toRow).filter((r): r is ToolRow => r !== undefined), loading: false });
    });
  }, []);

  return { ...state, setEnabled };
}
