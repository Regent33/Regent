'use client';
// Butler's floating-window registry: open/close, focus (z-order), and last
// position per window. Each opens in the first free column from the left, so
// two open panels never cover each other, and one alone leaves Regent's face
// free. One that was dragged comes back where it was.
// ponytail: no snap-docking yet — free drag + remembered positions; add snap
// zones when a second window type makes the cluster real.
import { useCallback, useState } from 'react';
import { stageSize } from '@/features/butler/viewmodels/stageSize';

export interface ButlerWindow {
  readonly id: string;
  readonly x: number;
  readonly y: number;
  readonly z: number;
  readonly open: boolean;
  /** It was dragged there. */
  readonly moved?: boolean;
}

export interface WindowsApi {
  readonly windows: readonly ButlerWindow[];
  readonly toggle: (id: string) => void;
  readonly focus: (id: string) => void;
  readonly move: (id: string, x: number, y: number) => void;
}

const [GAP, EDGE] = [16, 24];
/** Under the line at the top of the call. */
const TOP = 56;

/** The first place from the left where a panel this wide covers none of the
 * `taken` ones; against the right edge when there is none. */
export function freeColumn(taken: readonly { readonly x: number; readonly width: number }[], width: number, stage: number): number {
  const last = Math.max(EDGE, stage - EDGE - width);
  const starts = [EDGE, ...taken.map((t) => t.x + t.width + GAP)].sort((a, b) => a - b);
  return starts.find((x) => x >= EDGE && x <= last && taken.every((t) => x + width <= t.x || x >= t.x + t.width)) ?? last;
}

/** `widths`: the panels; a 0-wide entry (the media card) takes part in the
 * stacking order only: it finds its own place. */
export function useWindows(widths: Readonly<Record<string, number>>): WindowsApi {
  const [windows, setWindows] = useState<ButlerWindow[]>(() =>
    Object.keys(widths).map((id, i) => ({ id, x: EDGE, y: TOP, z: i + 1, open: false })),
  );

  const focus = useCallback((id: string) => {
    setWindows((ws) => {
      const top = Math.max(...ws.map((w) => w.z));
      return ws.map((w) => (w.id === id && w.z !== top ? { ...w, z: top + 1 } : w));
    });
  }, []);

  const toggle = useCallback((id: string) => {
    setWindows((ws) => {
      const top = Math.max(...ws.map((w) => w.z));
      const taken = ws.filter((w) => w.open && w.id !== id).map((w) => ({ x: w.x, width: widths[w.id] }));
      return ws.map((w) => {
        if (w.id !== id) return w;
        const x = w.open || w.moved ? w.x : freeColumn(taken, widths[id], stageSize().width);
        return { ...w, x, open: !w.open, z: top + 1 };
      });
    });
  }, [widths]);

  const move = useCallback((id: string, x: number, y: number) => {
    setWindows((ws) => ws.map((w) => (w.id === id ? { ...w, x, y, moved: true } : w)));
  }, []);

  return { windows, toggle, focus, move };
}
