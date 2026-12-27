'use client';
// How Regent looks, picked in Settings, Appearance (the theme has its own file).
// Kept on this computer. The first choice of each list is the default.
import { createStore, useStore } from '@/shared/state/store';

const CHOICES = {
  /** The desktop shines through the window around the paper. */
  glass: [true, false],
  /** Regent's picture beside the name. */
  picture: ['glasses', 'icon'],
  /** Butler gets the whole window. */
  foldOnCalls: [true, false],
  /** What a call shows: a face in dots, or the voice. One of the two. */
  call: ['face', 'voice'],
  /** His face looks over the lower edge of a new chat. */
  newChats: [false, true],
  /** The dots on the paper: moving, standing still, or none. */
  dots: ['lively', 'still', 'off'],
} as const;

export type Appearance = { readonly [K in keyof typeof CHOICES]: (typeof CHOICES)[K][number] };

const KEY = 'regent.appearance';

/** What was saved, with anything unknown or broken back at its default. */
export function readAppearance(saved: string | null): Appearance {
  let raw: Record<string, unknown> = {};
  try {
    raw = Object(JSON.parse(saved ?? '{}'));
  } catch {
    /* not JSON: all defaults */
  }
  return Object.fromEntries(
    Object.entries(CHOICES).map(([name, list]) => [name, list.find((choice) => choice === raw[name]) ?? list[0]]),
  ) as Appearance;
}

function stored(): string | null {
  try {
    return localStorage.getItem(KEY);
  } catch {
    return null; // private mode, or no browser at all
  }
}

const store = createStore<Appearance>(readAppearance(stored()));

export const appearance = store.getState;
export const onAppearance = store.subscribe;

export function setAppearance(patch: Partial<Appearance>): void {
  store.setState(patch);
  try {
    localStorage.setItem(KEY, JSON.stringify(store.getState()));
  } catch {
    /* the choice still holds until Regent closes */
  }
}

export function useAppearance<K extends keyof Appearance>(name: K): Appearance[K] {
  return useStore(store, (s) => s[name]);
}
