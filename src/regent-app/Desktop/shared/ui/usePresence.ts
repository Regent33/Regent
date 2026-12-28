'use client';
// Keeps a pop-up on screen while its exit plays (app/popups.css): `shown` is
// the value while it is live and for EXIT_MS after it goes, with `closing`
// true for that tail, which the pop-up passes on as `data-closing`. Works for
// a plain open flag or for the value a pop-up draws (a context menu's items).
import { useEffect, useState } from 'react';

/** The longest exit in popups.css. */
export const EXIT_MS = 150;

type Live<T> = T | null | undefined | false;

export function usePresence<T>(value: Live<T>): { shown: T | undefined; closing: boolean } {
  const live = value !== null && value !== undefined && value !== false;
  const [last, setLast] = useState<T | undefined>(live ? (value as T) : undefined);
  useEffect(() => {
    if (live) {
      setLast(value as T);
      return;
    }
    const id = window.setTimeout(() => setLast(undefined), EXIT_MS);
    return () => window.clearTimeout(id);
  }, [live, value]);
  return { shown: live ? (value as T) : last, closing: !live && last !== undefined };
}
