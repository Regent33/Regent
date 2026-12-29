// Messages sent while Regent works: they wait until the answer is there, or they
// stop it, as chosen with /queue on|off (`chat.while_busy`; the App has the same
// setting). Until somebody chooses, they wait here.
import { COPY } from "@app/config/brand.ts";
import { preview } from "@features/chat/domain/history.ts";
import type { ChatViewModel } from "@features/chat/presentation/useChat.ts";
import type { IRpcClient } from "@shared/kernel/contracts.ts";
import { useEffect, useRef, useState } from "react";

/** `begun`: what waited in the chat before this one, for the box. */
export function useWaiting(client: IRpcClient, chat: ChatViewModel, begun = "") {
  const { state } = chat;
  const items = useRef<string[]>([]);
  // The first of them stopped the answer to go out now.
  const takesOver = useRef(false);
  const [interrupts, setInterrupts] = useState(false);
  const [putBack, setPutBack] = useState<{ readonly text: string } | undefined>(
    begun === "" ? undefined : { text: begun },
  );
  useEffect(() => {
    void client.call<{ chat?: { while_busy?: string } }>("config.get", {}, 10_000).then((read) => {
      if (read.ok) setInterrupts(read.value?.chat?.while_busy === "interrupt");
    });
  }, [client]);

  const latest = useRef(chat);
  latest.current = chat;
  useEffect(() => {
    if (state.phase !== "idle" || items.current.length === 0) return;
    const { state: now, sendPrompt, note } = latest.current;
    // After a stop or an error nothing leaves by itself: the next message lifts
    // the emergency stop, and would start what was just stopped again.
    if (now.cut && !takesOver.current) {
      setPutBack({ text: items.current.splice(0).join("\n\n") });
      return note(COPY.waitingBack);
    }
    takesOver.current = false;
    const next = items.current.shift();
    if (next !== undefined) sendPrompt(next);
  }, [state.phase]);

  const wait = (text: string) => {
    if (state.phase !== "busy") return chat.sendPrompt(text);
    items.current.push(text);
    chat.note(COPY.waits(items.current.length, preview(text)));
  };

  /** The newest of them, for the box again. */
  const takeBack = () => items.current.pop();
  /** All of them, when the chat is left. */
  const takeAll = () => items.current.splice(0).join("\n\n");

  /** Sent now, or while an answer runs as chosen. */
  const deliver = (text: string) => {
    if (state.phase !== "busy" || !interrupts) return wait(text);
    items.current.unshift(text);
    takesOver.current = true;
    chat.interrupt();
  };

  /** `/queue`, `/queue on|off|clear`, `/queue <message>`. */
  const queue = (rest: string) => {
    if (/^clear$/i.test(rest)) return chat.note(COPY.queueCleared(items.current.splice(0).length));
    const chosen = /^(on|off)$/i.exec(rest)?.[1]?.toLowerCase();
    if (chosen === undefined) {
      return rest ? wait(rest) : chat.note(COPY.queueNow(!interrupts, items.current));
    }
    const value = chosen === "on" ? "queue" : "interrupt";
    void client.call("config.set", { path: "chat.while_busy", value }, 10_000).then((set) => {
      if (!set.ok) return latest.current.note(`⚠ /queue: ${set.error.message}`);
      setInterrupts(chosen === "off");
      latest.current.note(COPY.queueSet(chosen === "on"));
    });
  };

  return { deliver, queue, putBack, interrupts, takeBack, takeAll };
}
