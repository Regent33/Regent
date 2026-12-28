'use client';
// Loads what Regent remembers, or the Library's pages, when the page opens or
// switches between them, and again on `reload`. Outside the desktop shell there is nothing to ask, so the graph
// is empty rather than an error.
import { useCallback, useEffect, useState } from 'react';
import { deaconRead, isTauri } from '@/shared/infrastructure/rpc/client';
import { t } from '@/shared/i18n/t';
import { toGraph, type GraphSource, type MemoryGraph } from '@/features/graph/domain/memory';

export interface GraphDataState {
  readonly graph: MemoryGraph;
  readonly loading: boolean;
  readonly error?: string;
  readonly reload: () => void;
}

const EMPTY: MemoryGraph = { nodes: [], edges: [] };

export function useGraphData(view: GraphSource): GraphDataState {
  const [state, setState] = useState<Omit<GraphDataState, 'reload'>>({ graph: EMPTY, loading: true });
  const [attempt, setAttempt] = useState(0);

  useEffect(() => {
    if (!isTauri()) {
      setState({ graph: EMPTY, loading: false });
      return;
    }
    setState({ graph: EMPTY, loading: true });
    const [method, ask] = view === 'library' ? ['library.graph', {}] : ['memory.graph', { limit: 2000 }];
    return deaconRead(method, ask, (result) =>
      setState(
        result.ok
          ? { graph: toGraph(result.value, t().graph.you), loading: false }
          : { graph: EMPTY, loading: false, error: result.error.message },
      ),
    );
  }, [view, attempt]);

  return { ...state, reload: useCallback(() => setAttempt((n) => n + 1), []) };
}
