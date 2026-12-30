'use client';
// The dotted paper behind a chat, and the way from a new chat into a
// conversation: the message box stands in the middle under REGENT, and glides
// to the bottom as the first message goes.
import { useEffect, useLayoutEffect, useRef } from 'react';
import { useAppearance } from '@/shared/state/appearance';
import { useCallFace } from '@/shared/state/callFace';
import { paper, usePaper } from '@/shared/ui/dots/paper';

/** Regent looks over the paper's edge only with this much of its height free
 * under the starters. The top of the hair may stand behind them. */
const PEEK = 0.33;

export function useChatPaper(fresh: boolean, busy: boolean) {
  /** The chat's part of the sheet: the files panel may cover the rest. */
  const column = useRef<HTMLDivElement>(null);
  /** What holds the message box. */
  const dock = useRef<HTMLDivElement>(null);
  const left = useRef<number | undefined>(undefined);
  const peeks = useAppearance('newChats');
  const who = useCallFace();

  usePaper(fresh ? 'paper' : 'margins', () => {
    const [chat, box] = [column.current, dock.current];
    if (chat === null || box === null) return undefined;
    if (!fresh) return { middle: chat.offsetWidth / 2, words: [] };
    const free = chat.offsetHeight - box.offsetTop - box.offsetHeight - 22;
    return peeks && free > PEEK * chat.offsetHeight ? { picture: 'face' as const, peeks, who } : undefined;
  });
  // Switched on or off, or somebody else: the page turns into it.
  const shown = useRef(`${peeks} ${who}`);
  useEffect(() => {
    if (shown.current === `${peeks} ${who}`) return;
    shown.current = `${peeks} ${who}`;
    paper.turn();
  }, [peeks, who]);
  useEffect(() => {
    // The chat ends above the message box and whatever stands on it (jobs, side
    // answers, attachments): app/popups.css and ChatView read --dock.
    const seen = new ResizeObserver(() => {
      column.current?.style.setProperty('--dock', `${dock.current?.offsetHeight ?? 0}px`);
      paper.fit();
    });
    for (const ref of [column, dock]) if (ref.current !== null) seen.observe(ref.current);
    return () => seen.disconnect();
  }, []);
  // Rings run out from the message box while Regent works.
  useEffect(() => {
    if (!busy || dock.current === null) return undefined;
    paper.dots?.work(1, paper.spot(dock.current));
    return () => paper.dots?.work(0);
  }, [busy]);

  useLayoutEffect(() => {
    const [box, from] = [dock.current, left.current];
    left.current = undefined;
    if (fresh || box === null || from === undefined || matchMedia('(prefers-reduced-motion: reduce)').matches) return;
    box.animate([{ translate: `0 ${from - box.getBoundingClientRect().top}px` }, { translate: '0 0' }], {
      duration: 460,
      easing: 'cubic-bezier(0.77, 0, 0.175, 1)',
    });
  }, [fresh]);

  /** A message goes: one ring over the paper, and the box remembers where it stood. */
  const sent = () => {
    const box = dock.current;
    if (box === null) return;
    left.current = fresh ? box.getBoundingClientRect().top : undefined;
    paper.dots?.pulse(paper.spot(box.querySelector('[data-send]') ?? box));
  };
  return { column, dock, peeks, sent };
}
