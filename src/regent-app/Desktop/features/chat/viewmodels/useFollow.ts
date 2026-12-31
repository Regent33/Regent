'use client';
// The open chat, while a call works in it: see shared/contracts/followChat.
import { type Dispatch, useEffect, useRef } from 'react';
import { type HistoryRow, rowToItems } from '@/features/chat/data/eventDetails';
import { deaconRequest, isTauri } from '@/shared/infrastructure/rpc/client';
import type { ChatEvent } from '@/shared/kernel/transcript';
import { FOLLOW_MS, type Followed, type FollowedRow, followChat } from '../../../../../shared/contracts/followChat';

type Row = HistoryRow & FollowedRow;

export function useFollow(sessionId: string | undefined, busy: boolean, dispatch: Dispatch<ChatEvent>): void {
  const now = useRef({ busy, own: () => undefined as void });
  useEffect(() => {
    now.current.busy = busy;
    if (busy) now.current.own();
  }, [busy]);
  useEffect(() => {
    if (sessionId === undefined || !isTauri()) return;
    let alive = true;
    const chat = followChat<Row>({
      busy: () => !alive || now.current.busy,
      read: async (after, seen) => {
        const got = await deaconRequest<Followed<Row>>('session.history', { session_id: sessionId, after, seen });
        return got.ok ? got.value : undefined;
      },
      show: (rows) => dispatch({ type: 'followed', items: rows.flatMap(rowToItems) }),
    });
    now.current.own = chat.own;
    void chat.look();
    const timer = setInterval(() => void chat.look(), FOLLOW_MS);
    return () => {
      alive = false;
      clearInterval(timer);
    };
  }, [sessionId, dispatch]);
}
