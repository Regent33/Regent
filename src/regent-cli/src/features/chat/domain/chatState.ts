// What the chat in the terminal is showing right now, and how a line gets into
// it. Split from transcript.ts (file-size rule).
import type { Questionnaire, QuestionnaireAnswer } from "@features/chat/domain/questionnaire.ts";
import type { Step } from "@features/chat/domain/steps.ts";
import type { StepEnd, TranscriptEntry } from "@features/chat/domain/transcriptEntry.ts";

export type ChatPhase = "idle" | "busy" | "approving" | "questioning";

export interface Running extends Step {
  /** The engine's name for the tool: how its end is known. */
  readonly raw: string;
  readonly tool: string;
  /** When it began, in ms. */
  readonly began?: number | undefined;
}

export interface ChatState {
  readonly entries: readonly TranscriptEntry[];
  readonly streaming: string;
  readonly streamingActive: boolean;
  /** What the model is thinking right now, and for how long. */
  readonly thinking: { readonly text: string; readonly ms: number } | null;
  /** The steps at work right now. They go into the chat as they end. */
  readonly running: readonly Running[];
  readonly phase: ChatPhase;
  /** The last answer was stopped, or broke off. */
  readonly cut: boolean;
  readonly approval: {
    readonly tool: string;
    readonly action: string;
    readonly card: string;
    readonly why?: string | undefined;
  } | null;
  /** What Regent is about to remember, to show it once it is saved. */
  readonly toKeep?: string | undefined;
  /** They said no to the step that ends next, so it didn't go wrong. */
  readonly saidNo: boolean;
  /** The questionnaire in front of the human, plus the answers gathered so far
   *  — one `question.request` carries every question, so the "1 of 3" stepper
   *  lives here rather than being three separate round-trips. */
  readonly question: {
    readonly questionnaire: Questionnaire;
    readonly answers: QuestionnaireAnswer["answers"];
  } | null;
  /** What goes on behind the question that is up: a job's comes while the chat
   *  itself is idle, and then it is idle again. */
  readonly behind: "idle" | "busy";
  /** The question is a background job's or a coding task's: it outlives the
   *  chat's own turn. */
  readonly askedElsewhere: boolean;
  readonly nextId: number;
  // Latest context usage (for the status-line fill bar), from `turn.usage`.
  readonly contextTokens: number;
  readonly maxContextTokens: number;
  readonly model: string;
}

export const initialChatState: ChatState = {
  entries: [],
  streaming: "",
  streamingActive: false,
  thinking: null,
  running: [],
  phase: "idle",
  cut: false,
  approval: null,
  saidNo: false,
  question: null,
  behind: "busy",
  askedElsewhere: false,
  nextId: 0,
  contextTokens: 0,
  maxContextTokens: 0,
  model: "",
};

// Distributive Omit: a plain Omit<Union, K> collapses to the union's common
// keys, dropping kind-specific fields. This preserves each variant.
type NewEntry = TranscriptEntry extends infer T
  ? T extends TranscriptEntry
    ? Omit<T, "id">
    : never
  : never;

// Append an entry, assigning it the next id.
export function withEntry(s: ChatState, e: NewEntry): ChatState {
  const entry = { id: s.nextId, ...e } as TranscriptEntry;
  return { ...s, entries: [...s.entries, entry], nextId: s.nextId + 1 };
}

/** The first running step of that tool is over. `gone`: it never ran, so it leaves no line. */
export function endStep(
  s: ChatState,
  raw: string,
  how: { end?: StepEnd | undefined; now?: number | undefined; gone?: boolean },
): ChatState {
  const at = s.running.findIndex((step) => step.raw === raw);
  const step = s.running[at];
  if (!step) return s;
  const { raw: _, began, ...shown } = step;
  const rest = { ...s, running: s.running.filter((_, i) => i !== at) };
  if (how.gone) return rest;
  const ms = began !== undefined && how.now !== undefined ? { ms: how.now - began } : {};
  return withEntry(rest, { kind: "tool", ...shown, ...ms, ...(how.end ? { end: how.end } : {}) });
}

/** The answer is over: what still ran is told as cut short. */
export function endAll(s: ChatState): ChatState {
  return s.running.reduce((now, { raw }) => endStep(now, raw, { end: "cut" }), s);
}

// Thinking ends where the answer or a tool begins.
export function foldThought(s: ChatState): ChatState {
  if (!s.thinking) return s;
  return { ...withEntry(s, { kind: "thought", ...s.thinking }), thinking: null };
}

// Move the live streaming buffer into the transcript as an assistant entry.
export function commit(state: ChatState): ChatState {
  const s = foldThought(state);
  if (s.streamingActive && s.streaming.length > 0) {
    const committed = withEntry(s, { kind: "assistant", text: s.streaming, final: false });
    return { ...committed, streaming: "", streamingActive: false };
  }
  return { ...s, streaming: "", streamingActive: false };
}
