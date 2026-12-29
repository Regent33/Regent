import { COPY } from "@app/config/brand.ts";
import type { Answer, Question } from "@features/chat/domain/questionnaire.ts";
import { QuestionPrompt } from "@features/chat/presentation/components/QuestionPrompt.tsx";
import type { IRpcClient } from "@shared/kernel/contracts.ts";
import { inTerminal } from "@shared/utils/inTerminal.ts";
// "Should Regent remember this?" for what this chat wants to keep that may not
// be your own words (he had just read a page, a document, the screen). It asks
// when nothing else is going on; until now it waited in `regent memory pending`,
// where nobody saw it.
import { useCallback, useEffect, useRef, useState } from "react";

interface Waiting {
  readonly id: string;
  readonly content: string;
  readonly session_id?: string | null;
}

// "Later" comes first: an Enter meant for a message must not decide anything.
const CHOICES = [
  { id: "later", label: "Ask me later" },
  { id: "yes", label: "Yes, remember it" },
  { id: "no", label: "No" },
];

export function useKeep(
  client: IRpcClient,
  sessionId: string,
  free: boolean,
  note: (text: string) => void,
) {
  const [waiting, setWaiting] = useState<readonly Waiting[]>([]);
  // Answered or put off here: the next look at the list must not ask it again.
  const settled = useRef(new Set<string>());
  const told = useRef("");

  const look = useCallback(async () => {
    const res = await client.call<Waiting[]>("memory.pending", {}, 10_000);
    if (!res.ok || !Array.isArray(res.value)) return;
    setWaiting(res.value.filter((w) => w.session_id === sessionId && !settled.current.has(w.id)));
  }, [client, sessionId]);
  useEffect(() => {
    void look();
    return client.onNotification((event) => {
      if (event.method === "memory.waiting") void look();
    });
  }, [client, look]);

  const one = free ? waiting[0] : undefined;
  // All of it, above the card: nobody should say yes to words they can't see.
  useEffect(() => {
    if (!one || told.current === one.id) return;
    told.current = one.id;
    note(COPY.keepWhat(inTerminal(one.content)));
  }, [one, note]);

  const answer = async (said: Answer): Promise<void> => {
    if (!one) return;
    settled.current.add(one.id);
    setWaiting((all) => all.filter((w) => w.id !== one.id));
    const chosen = said.kind === "selected" ? said.option_ids[0] : "later";
    if (chosen !== "yes" && chosen !== "no") return note(COPY.keepLater);
    const method = chosen === "yes" ? "memory.approve" : "memory.reject";
    const res = await client.call<{ approved?: boolean }>(method, { id: one.id }, 30_000);
    if (!res.ok) return note(`⚠ ${res.error.message}`);
    if (chosen === "no") return note(COPY.keepNot);
    note(res.value.approved ? COPY.keepDone : COPY.keepGone);
  };

  const question: Question = {
    id: one?.id ?? "",
    prompt: COPY.keepAsk,
    kind: "single_select",
    options: CHOICES,
    allow_custom: false,
  };
  const later = () => void answer({ kind: "skipped" });
  const view = one ? (
    <QuestionPrompt
      key={one.id}
      question={question}
      step={1}
      total={1}
      isActive
      onAnswer={(said) => void answer(said)}
      onCustom={later}
      onSkip={later}
      onStop={later}
    />
  ) : null;
  return { active: one !== undefined, view };
}
