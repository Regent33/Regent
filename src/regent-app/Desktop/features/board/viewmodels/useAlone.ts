'use client';
// Whether agents take waiting tasks by themselves (`board.enabled`). Off until
// somebody turns it on, as it spends on its own.
import { useConfig } from '@/features/settings/viewmodels/useConfig';

const PATH = 'board.enabled';

export interface Alone {
  readonly on: boolean;
  readonly ready: boolean;
  readonly error?: string;
  set(on: boolean): void;
}

export function useAlone(): Alone {
  const config = useConfig();
  return {
    on: config.get(PATH) === true,
    ready: config.config !== undefined,
    error: config.writeError ?? config.error,
    set: (on) => config.set(PATH, on),
  };
}
