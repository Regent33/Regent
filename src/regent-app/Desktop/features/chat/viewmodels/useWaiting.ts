'use client';
// Messages that wait for Regent to be done. Kept out of the transcript: a line
// there ends the answer that is being written, and it looked stuck.
import { useCallback, useEffect, useRef, useState } from 'react';
import { backIntoBox, NEW_CHAT } from '@/features/chat/data/drafts';
import { afterTurn, type WaitingPrompt } from '@/features/chat/domain/promptQueue';
import type { TranscriptState } from '@/shared/kernel/transcript';

/** Words and files that go back into the box, before what stands there. */
export interface PutBack {
  readonly text: string;
  readonly files: readonly File[];
}

const together = (waiting: readonly WaitingPrompt[]): PutBack => ({
  text: waiting.map((w) => w.text).filter((text) => text !== '').join('\n\n'),
  files: waiting.flatMap((w) => w.attachments ?? []),
});

export function useWaiting({ busy, end, chat, send }: {
  busy: boolean;
  end: TranscriptState['end'];
  chat: string | undefined;
  send: (text: string, attachments?: readonly File[]) => void;
}) {
  const [items, setItems] = useState<readonly WaitingPrompt[]>([]);
  const [putBack, setPutBack] = useState<PutBack>();
  const list = useRef(items);
  const change = useCallback((next: readonly WaitingPrompt[]) => {
    list.current = next;
    setItems(next);
  }, []);
  const next = useRef(0);
  const add = useCallback((text: string, attachments?: readonly File[]) => {
    change([...list.current, { id: next.current++, text, attachments }]);
  }, [change]);
  /** One of them, or all, back into the box. */
  const takeBack = useCallback((id?: number) => {
    const back = list.current.filter((w) => id === undefined || w.id === id);
    if (back.length === 0) return;
    change(list.current.filter((w) => !back.includes(w)));
    setPutBack(together(back));
  }, [change]);

  const latest = useRef({ end, send });
  latest.current = { end, send };
  useEffect(() => {
    if (busy || list.current.length === 0) return;
    const does = afterTurn(latest.current.end);
    if (does === 'back') takeBack();
    if (does !== 'send') return;
    const [first, ...rest] = list.current;
    change(rest);
    latest.current.send(first.text, first.attachments);
  }, [busy, change, takeBack]);

  // Leaving while messages still wait: nobody would send them.
  const its = useRef(NEW_CHAT);
  useEffect(() => {
    its.current = chat ?? NEW_CHAT;
  }, [chat]);
  useEffect(() => () => backIntoBox(its.current, list.current), []);

  return { items, add, takeBack, putBack };
}
