'use client';
// One thing read for a view: on its way, there, or why not. What was opened is
// closed again when another file takes its place.
import { useEffect, useState } from 'react';

export type Read<T> =
  { readonly state: 'loading' } | { readonly state: 'ready'; readonly value: T } | { readonly state: 'failed'; readonly cause: unknown };

/** Reads again when `name` changes; `load` and `close` are taken as they were then. */
export function useRead<T>(name: string, load: () => Promise<T>, close?: (value: T) => void): Read<T> {
  const [read, setRead] = useState<{ name: string; now: Read<T> }>({ name, now: { state: 'loading' } });
  useEffect(() => {
    let alive = true;
    let opened: T | undefined;
    load().then(
      (value) => {
        if (!alive) return close?.(value);
        opened = value;
        setRead({ name, now: { state: 'ready', value } });
      },
      (cause: unknown) => alive && setRead({ name, now: { state: 'failed', cause } }),
    );
    return () => {
      alive = false;
      if (opened !== undefined) close?.(opened);
    };
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [name]);
  return read.name === name ? read.now : { state: 'loading' };
}
