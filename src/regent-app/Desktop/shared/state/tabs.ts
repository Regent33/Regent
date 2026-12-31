'use client';
// The chats open as tabs over the paper, in the order they were opened, kept
// for the next start. A new chat that has no name yet is not in here: it is
// the "New chat" tab until its first message.
import { createStore, useStore } from '@/shared/state/store';

const KEY = 'regent.tabs';
/** More than this and the oldest makes room. */
const MOST = 9;

function saved(): readonly string[] {
  try {
    const raw: unknown = JSON.parse(localStorage.getItem(KEY) ?? '[]');
    return Array.isArray(raw) ? raw.filter((id) => typeof id === 'string').slice(-MOST) : [];
  } catch {
    return [];
  }
}

const store = createStore<{ ids: readonly string[]; last?: string }>({ ids: saved() });

function keep(ids: readonly string[]): void {
  store.setState({ ids });
  try {
    localStorage.setItem(KEY, JSON.stringify(ids));
  } catch {
    /* they still stay until Regent closes */
  }
}

/** The chat on screen gets a tab, if it has none. */
export function showTab(id: string): void {
  const { ids } = store.getState();
  store.setState({ last: id });
  if (!ids.includes(id)) keep([...ids, id].slice(-MOST));
}

/** Takes a tab away. Returns the chat beside it, which is shown next. */
export function closeTab(id: string): string | undefined {
  const { ids, last } = store.getState();
  const at = ids.indexOf(id);
  const rest = ids.filter((other) => other !== id);
  const next = rest[Math.min(at, rest.length - 1)];
  if (last === id) store.setState({ last: next });
  keep(rest);
  return next;
}

/** A chat that was shortened goes on under another number, in the same tab. */
export function goOnAs(id: string, next: string): void {
  const { ids, last } = store.getState();
  if (last === id) store.setState({ last: next });
  keep([...new Set(ids.map((other) => (other === id ? next : other)))]);
}

export function useTabs(): readonly string[] {
  return useStore(store, (s) => s.ids);
}

/** Where a chat's address is. Nothing: a new chat. */
export const chatHref = (id?: string): string => (id === undefined ? '/' : `/?id=${encodeURIComponent(id)}`);

/** The chat you were in last, for the way back from another page. */
export const lastChat = (): string => chatHref(store.getState().last);
