'use client';
// The Library's check: what shows in the pages for free, then, after a price
// and a yes, the lines a model finds that disagree. It changes nothing. The
// page holds this, not the panel, so a search doesn't lose a paid answer.
import { useRef, useState } from 'react';
import { deaconRequest } from '@/shared/infrastructure/rpc/client';
import { toCost, toFindings, type Cost, type Finding } from '@/features/graph/domain/library';

export interface CheckState {
  readonly open: boolean;
  readonly findings?: readonly Finding[];
  /** What the model found, once it was asked. */
  readonly conflicts?: readonly Finding[];
  /** What asking it takes, while it waits for a yes. */
  readonly cost?: Cost;
  readonly busy?: 'checking' | 'comparing';
  readonly error?: string;
}

export interface LibraryCheck extends CheckState {
  readonly toggle: () => void;
  readonly price: () => void;
  readonly compare: () => void;
  readonly cancel: () => void;
}

export function useLibraryCheck(): LibraryCheck {
  const [state, setState] = useState<CheckState>({ open: false });
  // Closed meanwhile: the answer is dropped.
  const asked = useRef(0);

  const ask = async (params: Record<string, unknown>, busy: CheckState['busy'], read: (value: unknown) => Partial<CheckState>) => {
    const mine = ++asked.current;
    setState((now) => ({ ...now, open: true, busy, cost: undefined, error: undefined }));
    const result = await deaconRequest('library.check', params);
    if (mine !== asked.current) return;
    setState((now) => ({ ...now, busy: undefined, ...(result.ok ? read(result.value) : { error: result.error.message }) }));
  };

  return {
    ...state,
    toggle: () => {
      if (!state.open) return void ask({}, 'checking', (value) => ({ findings: toFindings(value) }));
      asked.current += 1;
      setState({ open: false });
    },
    price: () => void ask({ deep: true }, 'checking', (value) => ({ cost: toCost(value) })),
    compare: () => {
      if (state.cost === undefined) return;
      void ask({ deep: true, yes: true }, 'comparing', (value) => ({ conflicts: toFindings(value) }));
    },
    cancel: () => setState((now) => ({ ...now, cost: undefined })),
  };
}
