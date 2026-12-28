// The newest shot the shell sent this window: the pending one on first load
// (the page can load after the first event), then each `pointer` event.
import { invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';
import { useEffect, useState } from 'react';

/** Logical pixels in this window (src-tauri/src/pointer.rs `Shot`). */
export interface Shot {
  readonly seq: number;
  readonly x: number;
  readonly y: number;
  readonly from_x: number;
  readonly from_y: number;
  readonly label: string;
  /** The thing's size, 0 when unknown: what a mark goes round. */
  readonly w: number;
  readonly h: number;
  /** "arrow", or a mark drawn round it: "circle", "box", "underline", "trace". */
  readonly mark: string;
  /** A line or an edge's two ends, for a trace. */
  readonly line: readonly number[] | null;
  /** Text over several lines: `[left, top, width, height]` of each. */
  readonly lines: readonly (readonly number[])[];
  /** What to write beside it, else empty. */
  readonly note: string;
  /** The first thing this answer points at. */
  readonly first: boolean;
  /** "slow" or "fast", the owner's setting; empty for normal. */
  readonly speed: string;
}

export function usePointerShot(): Shot | null {
  const [shot, setShot] = useState<Shot | null>(null);
  useEffect(() => {
    let live = true;
    const take = (next: Shot | null) => {
      if (live && next) setShot((cur) => (cur && cur.seq >= next.seq ? cur : next));
    };
    void invoke<Shot | null>('pointer_pending').then(take, () => undefined);
    const unlisten = listen<Shot>('pointer', (e) => take(e.payload));
    return () => {
      live = false;
      void unlisten.then((stop) => stop());
    };
  }, []);
  return shot;
}
