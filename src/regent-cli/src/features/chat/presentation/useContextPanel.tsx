import type { ChatPort } from "@features/chat/domain/chatPort.ts";
import type { ChatState } from "@features/chat/domain/transcript.ts";
import { ContextPanel, sectionsOf } from "@features/chat/presentation/components/ContextPanel.tsx";
import { short } from "@features/insights/domain/usageReport.ts";
// `/context`: how full this chat is and with what, in a window to fold and to shorten
// from; `/compact` shortens without it. The App has the same above "Context".
import { useInput } from "ink";
import { useState } from "react";
import type { Budget } from "../../../../../shared/contracts/contextShare.ts";

export function useContextPanel(
  port: ChatPort,
  state: ChatState,
  model: string,
  note: (text: string) => void,
) {
  const [budget, setBudget] = useState<Budget | null>(null);
  const [at, setAt] = useState(0);
  // One at a time, so it stays smaller than the window it is drawn in.
  const [open, setOpen] = useState("all");
  const [shortening, setShortening] = useState(false);
  const active = budget !== null;

  const read = async (): Promise<Budget> => {
    const res = await port.contextBudget();
    // While an answer runs the engine only knows the instructions: the last count stands in.
    const known = { used: state.contextTokens, max: state.maxContextTokens };
    return { ...known, ...(res.ok ? res.value : {}) };
  };
  const show = async (): Promise<void> => {
    const now = await read();
    if (!now.max) return note("Nothing sent yet, so nothing is filled.");
    setAt(0);
    setOpen("all");
    setBudget(now);
  };
  const compact = async (): Promise<void> => {
    if (shortening) return;
    setShortening(true);
    const res = await port.compact();
    setShortening(false);
    if (!res.ok) return note(`⚠ /compact: ${res.error.message}`);
    const { compacted, before = 0, after = 0 } = res.value;
    note(
      compacted
        ? `✓ shortened from ${short(before)} to ${short(after)} tokens; all of it stays in the chat`
        : "there is nothing old enough to shorten yet",
    );
    const now = compacted ? await read() : null;
    if (now) setBudget((was) => was && now);
  };

  const sections = budget ? sectionsOf(budget) : [];
  useInput(
    (input, key) => {
      if (key.escape || (key.ctrl && input === "c")) return setBudget(null);
      if (key.upArrow) return setAt((n) => Math.max(0, n - 1));
      if (key.downArrow) return setAt((n) => Math.min(sections.length - 1, n + 1));
      if (input === "c") return void compact();
      const id = sections[at]?.id;
      if ((key.return || input === " ") && id) setOpen((now) => (now === id ? "" : id));
    },
    { isActive: active },
  );

  const view = budget ? (
    <ContextPanel budget={budget} model={model} at={at} open={open} shortening={shortening} />
  ) : null;
  return { show, compact, active, view };
}
