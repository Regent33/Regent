'use client';
// A field that still has its words after a look at another page, until it is
// saved. For as long as the App is open.
import { useCallback, useState } from 'react';

const kept = new Map<string, unknown>();

/** Like useState. Without a name nothing is kept: a form that changes what is
 * there already starts from that. */
export function useKept<T>(name: string | undefined, initial: T): readonly [T, (next: T) => void] {
  const [value, set] = useState<T>(() => (name !== undefined && kept.has(name) ? (kept.get(name) as T) : initial));
  const keep = useCallback(
    (next: T) => {
      if (name !== undefined) kept.set(name, next);
      set(next);
    },
    [name],
  );
  return [value, keep];
}

/** Saved: the next one starts empty. */
export function letGo(form: string): void {
  for (const name of [...kept.keys()]) if (name.startsWith(`${form}.`)) kept.delete(name);
}
