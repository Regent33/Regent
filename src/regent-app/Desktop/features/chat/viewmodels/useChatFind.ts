'use client';
// Find in chat (Ctrl+F): what is typed, which match is current, and keeping
// both right while a reply is still being written.
import { type RefObject, useCallback, useEffect, useLayoutEffect, useRef, useState } from 'react';
import { takeAskedWords, useAskedWords } from '@/shared/state/findInChat';
import { nextMatch, startAt } from '@/features/chat/domain/findText';
import { type Spot, bottomIn, findSpots, paint, reveal, sameSpot } from '@/features/chat/data/pageText';

/** Looks again this long after the chat changes, so a stream of words costs a
 * few searches a second. */
const REFRESH_MS = 150;
/** The find bar and the gap over it (ChatFind). */
const BAR_PX = 52;

export interface ChatFind {
  readonly open: boolean;
  readonly query: string;
  readonly count: number;
  /** -1 when nothing matches. */
  readonly current: number;
  readonly input: RefObject<HTMLInputElement | null>;
  readonly setQuery: (query: string) => void;
  readonly go: (step: 1 | -1) => void;
  readonly close: () => void;
}

/** Ctrl+F belongs to whatever is in front: the files panel (its editor and
 * terminal have their own find), a dialog, Butler, or a chat that is hidden. */
function chatIsInFront(view: HTMLElement | null, target: EventTarget | null): boolean {
  return (
    view !== null &&
    view.offsetParent !== null &&
    document.querySelector('[aria-modal="true"]') === null &&
    !(target instanceof Element && target.closest('aside') !== null)
  );
}

/** `view` is the chat's scroll area. `hold` stops it following the newest words
 * while the reader is on a match. */
export function useChatFind(view: RefObject<HTMLElement | null>, hold: (held: boolean) => void, sessionId?: string): ChatFind {
  const [open, setOpen] = useState(false);
  const [query, setQuery] = useState('');
  const [found, setFound] = useState({ count: 0, current: -1 });
  const input = useRef<HTMLInputElement>(null);
  const spots = useRef<readonly Spot[]>([]);
  const current = useRef(-1);

  const point = useCallback((at: number) => {
    current.current = at;
    paint('chat-find-current', at === -1 ? [] : [spots.current[at]]);
    setFound({ count: spots.current.length, current: at });
  }, []);

  const goTo = useCallback(
    (at: number) => {
      point(at);
      hold(at !== -1);
      if (at !== -1 && view.current !== null) reveal(view.current, spots.current[at]);
    },
    [hold, point, view],
  );

  const close = useCallback(() => {
    setOpen(false);
    document.querySelector<HTMLElement>('[data-composer] textarea')?.focus();
  }, []);

  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      if (e.defaultPrevented || !chatIsInFront(view.current, e.target)) return;
      if (e.key === 'Escape' && open) {
        e.preventDefault();
        close();
      } else if ((e.ctrlKey || e.metaKey) && !e.shiftKey && !e.altKey && e.key.toLowerCase() === 'f') {
        e.preventDefault();
        setOpen(true);
        input.current?.focus(); // already open: start over
        input.current?.select();
      }
    };
    window.addEventListener('keydown', onKey);
    return () => window.removeEventListener('keydown', onKey);
  }, [open, close, view]);

  // A search found this chat by its words: it opens at them.
  const asked = useAskedWords(sessionId);
  useEffect(() => {
    if (asked === undefined) return;
    takeAskedWords();
    setQuery(asked);
    setOpen(true);
  }, [asked]);

  // Room for the bar above the first message. Further down the words stay where
  // they are: the view moves along.
  useLayoutEffect(() => {
    const el = view.current;
    if (!open || el === null) return undefined;
    const pad = (px: number, by: number) => {
      const top = el.scrollTop;
      el.style.paddingTop = px === 0 ? '' : `${px}px`;
      if (top > 0) el.scrollTop = Math.max(0, top + by);
    };
    pad(BAR_PX, BAR_PX);
    return () => pad(0, -BAR_PX);
  }, [open, view]);

  // Opened again: the last search is there, ready to be typed over.
  useEffect(() => {
    if (open) input.current?.select();
  }, [open]);

  // A new search starts from what is on screen; words that arrive later only
  // refresh the count and keep the reader's place.
  useEffect(() => {
    const el = view.current;
    if (!open || el === null) return;
    spots.current = findSpots(el, query);
    paint('chat-find', spots.current);
    goTo(startAt(spots.current.length, (i) => bottomIn(el, spots.current[i])));

    let timer: ReturnType<typeof setTimeout> | undefined;
    const refresh = () => {
      timer = undefined;
      const was = spots.current[current.current] as Spot | undefined;
      spots.current = findSpots(el, query);
      paint('chat-find', spots.current);
      const same = was === undefined ? -1 : spots.current.findIndex((spot) => sameSpot(spot, was));
      point(same !== -1 ? same : Math.min(Math.max(current.current, 0), spots.current.length - 1));
    };
    const watcher = new MutationObserver(() => {
      timer ??= setTimeout(refresh, REFRESH_MS);
    });
    // `open`: a Thinking or tool row was unfolded, so its words now show.
    watcher.observe(el, { childList: true, characterData: true, subtree: true, attributeFilter: ['open'] });
    return () => {
      watcher.disconnect();
      clearTimeout(timer);
      spots.current = [];
      paint('chat-find', []);
      paint('chat-find-current', []);
      hold(false);
    };
  }, [open, query, view, goTo, point, hold]);

  const go = (step: 1 | -1) => goTo(nextMatch(current.current, spots.current.length, step));
  return { open, query, ...found, input, setQuery, go, close };
}
