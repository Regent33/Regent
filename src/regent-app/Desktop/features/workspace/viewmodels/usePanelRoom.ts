'use client';
// Room for the files beside the chat. The chat needs what it takes to write and
// read in; the files get the rest of the row the two share.
import { type RefObject, useCallback, useEffect } from 'react';
import { chatsBesideFiles } from '@/shared/state/rail';

/** The message box with its controls, and lines long enough to read. */
const CHAT_MIN = 560;
const GAP = 8;
export const PANEL_MIN = 300;
/** Below this the menu, the Chats panel, a chat and the files don't all fit. */
const TIGHT = '(max-width: 1450px)';

/** For the panel's style, so it also gives way when the window shrinks. */
export const PANEL_MAX = `max(${PANEL_MIN}px, calc(100% - ${CHAT_MIN + GAP}px))`;

/** The same limit in px, for a drag. While the files are open in a small
 *  window the Chats panel steps aside. */
export function usePanelRoom(panel: RefObject<HTMLElement | null>): () => number {
  useEffect(() => {
    const tight = matchMedia(TIGHT);
    const settle = () => chatsBesideFiles(tight.matches);
    settle();
    tight.addEventListener('change', settle);
    return () => {
      tight.removeEventListener('change', settle);
      chatsBesideFiles(false);
    };
  }, []);
  return useCallback(
    () => Math.max(PANEL_MIN, (panel.current?.parentElement?.clientWidth ?? 0) - CHAT_MIN - GAP),
    [panel],
  );
}
