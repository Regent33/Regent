'use client';
// Status-bar model menu: `model.list` rows fetched lazily (only once the
// panel opens), `model.set` on pick. The backend's `note` from model.set
// shows for a few seconds then clears — never a persistent banner.
import { useCallback, useEffect, useState } from 'react';
import { deaconRead, deaconRequest, isTauri } from '@/shared/infrastructure/rpc/client';
import { modelFrom, modelName } from '@/shared/ui/displayModel';

export interface ModelOption {
  readonly id: string;
  readonly label: string;
  /** Who runs it: the same model can come from two places. */
  readonly from?: string;
  readonly current: boolean;
}

export interface ModelMenuState {
  readonly open: boolean;
  readonly toggle: () => void;
  readonly close: () => void;
  readonly items: readonly ModelOption[];
  readonly loading: boolean;
  /** Asked, and there is no model at all. */
  readonly empty: boolean;
  readonly error?: string;
  readonly note?: string;
  readonly select: (id: string) => void;
}

const NOTE_MS = 4000;

/** One `model.list` row. The id stays whole (it is what `model.set` takes);
 * `from` names the provider once, never `nvidia/nvidia/…`. */
export function toOption(value: unknown): ModelOption | undefined {
  if (typeof value !== 'object' || value === null) return undefined;
  const v = value as Record<string, unknown>;
  const id = typeof v.id === 'string' ? v.id : undefined;
  if (id === undefined) return undefined;
  const from = modelFrom(id);
  return { id, label: modelName(id), ...(from === undefined ? {} : { from }), current: v.current === true };
}

/** Called by the status bar once a `model.set` succeeds, so the base model
 * label (from useStatus) reflects the change without its own refetch. */
export function useModelMenu(onChanged: () => void): ModelMenuState {
  const [open, setOpen] = useState(false);
  const [items, setItems] = useState<readonly ModelOption[]>([]);
  const [empty, setEmpty] = useState(false);
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState<string>();
  const [note, setNote] = useState<string>();

  useEffect(() => {
    if (!open || !isTauri()) return;
    return deaconRead('model.list', {}, (result) => {
      setLoading(false);
      if (!result.ok) {
        setError(result.error.message);
        return;
      }
      const list = Array.isArray(result.value) ? result.value : [];
      setEmpty(list.length === 0);
      setItems(list.map(toOption).filter((o): o is ModelOption => o !== undefined));
      setError(undefined);
    });
  }, [open]);

  useEffect(() => {
    if (note === undefined) return;
    const timer = setTimeout(() => setNote(undefined), NOTE_MS);
    return () => clearTimeout(timer);
  }, [note]);

  const select = useCallback(
    (id: string) => {
      void deaconRequest<{ model?: string; note?: string }>('model.set', { model: id }).then((result) => {
        if (!result.ok) {
          setError(result.error.message);
          return;
        }
        setItems((prev) => prev.map((o) => ({ ...o, current: o.id === id })));
        setNote(result.value.note);
        onChanged();
        setOpen(false);
      });
    },
    [onChanged],
  );

  return {
    open,
    toggle: () => setOpen((o) => !o),
    close: () => setOpen(false),
    items,
    loading,
    empty,
    error,
    note,
    select,
  };
}
