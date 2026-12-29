'use client';
import { useEffect, useState } from 'react';

/** The time as it is drawn, and drawn again every so often: "today" becomes
 * "yesterday" while you look. */
export function useNow(everyMs: number): Date {
  const [, again] = useState(0);
  useEffect(() => {
    const id = window.setInterval(() => again((n) => n + 1), everyMs);
    return () => window.clearInterval(id);
  }, [everyMs]);
  return new Date();
}
