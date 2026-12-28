// Words a chat should open its find bar with: a search found them in it.
import { createStore, useStore } from '@/shared/state/store';

const store = createStore<{ id?: string; words?: string }>({});

export function findInChat(id: string, words: string): void {
  store.setState({ id, words });
}

/** What this chat was asked to find. Take it, so it happens once. */
export const useAskedWords = (id: string | undefined): string | undefined =>
  useStore(store, (s) => (id !== undefined && s.id === id ? s.words : undefined));

export const takeAskedWords = (): void => store.setState({ id: undefined, words: undefined });
