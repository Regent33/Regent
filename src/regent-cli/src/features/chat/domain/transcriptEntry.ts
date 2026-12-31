// One line of the chat in the terminal. Split from transcript.ts (file-size rule).

import type { Step } from "@features/chat/domain/steps.ts";

/** How a step ended when it didn't simply work: it failed, or the answer was over first. */
export type StepEnd = "failed" | "cut";

export type TranscriptEntry =
  | { id: number; kind: "user"; text: string }
  // `final` = the authoritative end-of-turn reply (framed); mid-turn preambles
  // committed when a tool interrupts are non-final (rendered plain, not boxed).
  | { id: number; kind: "assistant"; text: string; final: boolean }
  // What the model thought before it answered or acted: private, never part of
  // the reply.
  | { id: number; kind: "thought"; text: string; ms: number }
  | ({ id: number; kind: "tool"; tool: string; end?: StepEnd; ms?: number } & Step)
  | { id: number; kind: "approvalAsk"; tool: string; action: string; why?: string }
  // `what`: the first line of it, as its card is gone by then.
  | { id: number; kind: "approvalResolved"; approved: boolean; what?: string }
  // The card itself is drawn live below <Static> (it's interactive); these two
  // are the scrollback record of what was asked and what was answered.
  | { id: number; kind: "questionAsk"; count: number }
  | { id: number; kind: "questionResolved"; lines: readonly string[]; cancelled: boolean }
  | { id: number; kind: "outbound"; target: string; text: string }
  | { id: number; kind: "note"; text: string };
