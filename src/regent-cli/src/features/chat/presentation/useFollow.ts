// The open chat, while a call works in it: see shared/contracts/followChat.
import type { ChatPort } from "@features/chat/domain/chatPort.ts";
import { fromHistory } from "@features/chat/domain/oldChat.ts";
import type { ChatAction } from "@features/chat/domain/transcript.ts";
import { type Dispatch, useEffect, useRef } from "react";
import { FOLLOW_MS, followChat } from "../../../../../shared/contracts/followChat.ts";

export function useFollow(port: ChatPort, busy: boolean, dispatch: Dispatch<ChatAction>): void {
  const now = useRef({ busy, own: () => {} });
  useEffect(() => {
    now.current.busy = busy;
    if (busy) now.current.own();
  }, [busy]);
  useEffect(() => {
    let alive = true;
    const chat = followChat({
      busy: () => !alive || now.current.busy,
      read: async (after, seen) => {
        const got = await port.since(after, seen);
        return got.ok ? got.value : undefined;
      },
      show: (rows) => dispatch({ type: "followed", entries: fromHistory(rows) }),
    });
    now.current.own = chat.own;
    void chat.look();
    const timer = setInterval(() => void chat.look(), FOLLOW_MS);
    return () => {
      alive = false;
      clearInterval(timer);
    };
  }, [port, dispatch]);
}
