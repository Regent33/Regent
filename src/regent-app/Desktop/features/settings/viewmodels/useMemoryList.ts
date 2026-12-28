'use client';
// Memory & Context list — memory.list rows; memory.pin/memory.unpin toggle a
// row, memory.forget removes it. The two-click "are you sure" confirm for
// forget is presentation-layer state (this hook just executes once asked).
import { useCallback, useEffect, useState } from 'react';
import { deaconRead, deaconRequest, isTauri } from '@/shared/infrastructure/rpc/client';

export interface MemoryNode {
  readonly id: string;
  readonly kind?: string;
  readonly name?: string;
  readonly content?: string;
  readonly pinned: boolean;
}

export interface MemoryListState {
  readonly nodes: readonly MemoryNode[];
  readonly loading: boolean;
  readonly error?: string;
  /** Why the last pin or forget did not happen. */
  readonly refused?: string;
  readonly togglePin: (node: MemoryNode) => void;
  readonly forget: (id: string) => void;
  readonly refetch: () => void;
}

function toNode(value: unknown): MemoryNode | undefined {
  if (typeof value !== 'object' || value === null) return undefined;
  const v = value as Record<string, unknown>;
  const id = typeof v.id === 'string' ? v.id : undefined;
  if (id === undefined) return undefined;
  return {
    id,
    kind: typeof v.kind === 'string' ? v.kind : undefined,
    name: typeof v.name === 'string' ? v.name : undefined,
    content: typeof v.content === 'string' ? v.content : undefined,
    pinned: v.pinned === true,
  };
}

export function useMemoryList(): MemoryListState {
  const [nodes, setNodes] = useState<readonly MemoryNode[]>([]);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string>();
  const [refused, setRefused] = useState<string>();
  const [reload, setReload] = useState(0);

  useEffect(() => {
    if (!isTauri()) {
      setLoading(false);
      return;
    }
    return deaconRead('memory.list', {}, (result) => {
      if (!result.ok) {
        setError(result.error.message);
        setLoading(false);
        return;
      }
      const list = Array.isArray(result.value) ? result.value : [];
      setNodes(list.map(toNode).filter((n): n is MemoryNode => n !== undefined));
      setError(undefined);
      setLoading(false);
    });
  }, [reload]);

  const refetch = useCallback(() => setReload((n) => n + 1), []);

  const act = useCallback(
    (method: string, id: string) => {
      setRefused(undefined);
      void deaconRequest(method, { id }).then((result) => {
        if (result.ok) return;
        setRefused(result.error.message);
        refetch(); // it is still there
      });
    },
    [refetch],
  );

  const togglePin = useCallback(
    (node: MemoryNode) => {
      const method = node.pinned ? 'memory.unpin' : 'memory.pin';
      setNodes((prev) => prev.map((n) => (n.id === node.id ? { ...n, pinned: !n.pinned } : n)));
      act(method, node.id);
    },
    [act],
  );

  const forget = useCallback(
    (id: string) => {
      setNodes((prev) => prev.filter((n) => n.id !== id));
      act('memory.forget', id);
    },
    [act],
  );

  return { nodes, loading, error, refused, togglePin, forget, refetch };
}
