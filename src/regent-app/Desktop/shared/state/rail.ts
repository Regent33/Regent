'use client';
// The panels at the left: the menu with everything (Ctrl/⌘ B) and the Chats
// panel beside it. Both fold away, and stay how you left them. A call can fold
// the menu for as long as it lasts (Settings, Appearance).
import { createStore, useStore } from '@/shared/state/store';

/** How wide the Chats panel can be, in px (app/paper.css, --chats). */
export const CHATS_WIDTH = { least: 200, usual: 256, most: 460 } as const;

interface Panels {
  readonly open: boolean;
  readonly chats: boolean;
  readonly width: number;
  /** On a call only: open or folded, apart from how you keep it otherwise. */
  readonly call?: boolean;
  /** The same, for as long as the App fills the screen. */
  readonly full?: boolean;
  /** The Chats panel while the files stand beside the chat in a window too
   *  small for all three, apart from how you keep it otherwise. */
  readonly beside?: boolean;
}

const KEY = 'regent.panels';

function saved(): Panels {
  try {
    const raw = Object(JSON.parse(localStorage.getItem(KEY) ?? '{}')) as Partial<Panels>;
    const { least, usual, most } = CHATS_WIDTH;
    const width = typeof raw.width === 'number' ? Math.min(most, Math.max(least, raw.width)) : usual;
    return { open: raw.open !== false, chats: raw.chats !== false, width };
  } catch {
    return { open: true, chats: true, width: CHATS_WIDTH.usual };
  }
}

const store = createStore<Panels>(saved());

function keep(patch: Partial<Panels>): void {
  store.setState(patch);
  const { open, chats, width } = store.getState();
  try {
    localStorage.setItem(KEY, JSON.stringify({ open, chats, width }));
  } catch {
    /* they still stay put until Regent closes */
  }
}

const railOpen = ({ full, call, open }: Panels) => full ?? call ?? open;
const chatsOpen = ({ beside, chats }: Panels) => beside ?? chats;

export function toggleRail(): void {
  const now = store.getState();
  if (now.full !== undefined) store.setState({ full: !now.full });
  else if (now.call !== undefined) store.setState({ call: !now.call });
  else keep({ open: !now.open });
}

/** A call begins (`fold`: the menu makes room for it) or, with nothing, ends. */
export function railOnCall(fold?: boolean): void {
  store.setState({ call: fold === undefined ? undefined : !fold && store.getState().open });
}

/** Full screen begins folded, and after it the menu is as it was. */
export function railInFull(on: boolean): void {
  store.setState({ full: on ? false : undefined });
}

export function showChats(chats: boolean): void {
  if (store.getState().beside !== undefined) store.setState({ beside: chats });
  else keep({ chats });
}

/** The files open where the window has no room for the Chats panel as well: it
 *  steps aside, and comes back when they close or the window grows. */
export function chatsBesideFiles(tight: boolean): void {
  store.setState({ beside: tight ? false : undefined });
}

export const chatsWidth = (): number => store.getState().width;

export function keepChatsWidth(width: number): void {
  if (width !== chatsWidth()) keep({ width });
}

export function useRailOpen(): boolean {
  return useStore(store, railOpen);
}

export function useChatsOpen(): boolean {
  return useStore(store, chatsOpen);
}

/** For tests: what a component would see now. */
export const panelsNow = () => ({ rail: railOpen(store.getState()), chats: chatsOpen(store.getState()) });
