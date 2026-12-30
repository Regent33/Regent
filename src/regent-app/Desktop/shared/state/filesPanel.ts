'use client';
// Whether the files stand beside the chat: opened by the button over the
// paper, or by an Alt+click on a file in the chat (shared/ui/PathText).
import { createStore, useStore } from '@/shared/state/store';

const store = createStore({ open: false });

export const showFiles = (open: boolean): void => store.setState({ open });
export const useFilesOpen = (): boolean => useStore(store, (s) => s.open);
