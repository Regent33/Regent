// The chat transcript reducer — a pure (state, action) → state fold of deacon
// notifications and local user actions. This is the testable heart of the chat
// surface; it mirrors the Go view.go handleNotif semantics exactly so the two
// front-ends behave identically. No I/O, no framework imports.

// brand holds every CLI-facing string; a notice built inline here would be the
// only one on this surface that bypasses the catalog. Pure constants, so the
// "no I/O, no framework imports" rule above still holds.
import { COPY } from "@app/config/brand.ts";
import { withoutPartial } from "@features/chat/domain/finalReply.ts";
import type { Questionnaire, QuestionnaireAnswer } from "@features/chat/domain/questionnaire.ts";
export type ChatPhase = "idle" | "busy" | "approving" | "questioning";

export type TranscriptEntry =
  | { id: number; kind: "user"; text: string }
  // `final` = the authoritative end-of-turn reply (framed); mid-turn preambles
  // committed when a tool interrupts are non-final (rendered plain, not boxed).
  | { id: number; kind: "assistant"; text: string; final: boolean }
  // What the model thought before it answered or acted: private, never part of
  // the reply.
  | { id: number; kind: "thought"; text: string; ms: number }
  | { id: number; kind: "tool"; tool: string }
  | { id: number; kind: "toolError"; tool: string }
  | { id: number; kind: "approvalAsk"; tool: string; action: string }
  | { id: number; kind: "approvalResolved"; approved: boolean }
  // The card itself is drawn live below <Static> (it's interactive); these two
  // are the scrollback record of what was asked and what was answered.
  | { id: number; kind: "questionAsk"; count: number }
  | { id: number; kind: "questionResolved"; lines: readonly string[]; cancelled: boolean }
  | { id: number; kind: "outbound"; target: string; text: string }
  | { id: number; kind: "note"; text: string };

export interface ChatState {
  readonly entries: readonly TranscriptEntry[];
  readonly streaming: string;
  readonly streamingActive: boolean;
  /** What the model is thinking right now, and for how long. */
  readonly thinking: { readonly text: string; readonly ms: number } | null;
  readonly phase: ChatPhase;
  readonly approval: {
    readonly tool: string;
    readonly action: string;
    readonly card: string;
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
  phase: "idle",
  approval: null,
  saidNo: false,
  question: null,
  nextId: 0,
  contextTokens: 0,
  maxContextTokens: 0,
  model: "",
};

export type ChatAction =
  | { type: "userMessage"; text: string }
  // `words`: what they typed instead of a plain yes or no.
  | { type: "approvalResolved"; approved: boolean; words?: string | undefined }
  // Recorded per question as the stepper advances; the card stays open.
  | { type: "questionProgress"; answers: QuestionnaireAnswer["answers"] }
  // The whole card is done (submitted or dismissed) and the turn resumes.
  | { type: "questionResolved"; lines: readonly string[]; cancelled: boolean }
  | { type: "note"; text: string }
  // The deacon turned the prompt down: no turn started, so none will end.
  | { type: "refused"; text: string }
  | { type: "streamClosed" }
  | { type: "deaconEvent"; method: string; params: Record<string, unknown> };

// Distributive Omit: a plain Omit<Union, K> collapses to the union's common
// keys, dropping kind-specific fields. This preserves each variant.
type NewEntry = TranscriptEntry extends infer T
  ? T extends TranscriptEntry
    ? Omit<T, "id">
    : never
  : never;

// Append an entry, assigning it the next id.
function withEntry(s: ChatState, e: NewEntry): ChatState {
  const entry = { id: s.nextId, ...e } as TranscriptEntry;
  return { ...s, entries: [...s.entries, entry], nextId: s.nextId + 1 };
}

// Thinking ends where the answer or a tool begins.
function foldThought(s: ChatState): ChatState {
  if (!s.thinking) return s;
  return { ...withEntry(s, { kind: "thought", ...s.thinking }), thinking: null };
}

// Move the live streaming buffer into the transcript as an assistant entry.
function commit(state: ChatState): ChatState {
  const s = foldThought(state);
  if (s.streamingActive && s.streaming.length > 0) {
    const committed = withEntry(s, { kind: "assistant", text: s.streaming, final: false });
    return { ...committed, streaming: "", streamingActive: false };
  }
  return { ...s, streaming: "", streamingActive: false };
}

const str = (params: Record<string, unknown>, key: string): string =>
  typeof params[key] === "string" ? (params[key] as string) : "";

/** The sentence a memory step wants to keep. Its words come cut short. */
function toRemember(params: Record<string, unknown>): string | undefined {
  if (str(params, "tool") !== "memory") return undefined;
  const found = /"content":"((?:[^"\\]|\\.)*)("?)/.exec(str(params, "args_summary"));
  if (!found?.[1]) return undefined;
  const words = found[1].replace(/\\n/g, " ").replace(/\\(.)/g, "$1");
  return found[2] ? words : `${words}…`;
}

const isSaved = (params: Record<string, unknown>): boolean =>
  /"(?:result":"(?:saved|replaced)|saved":true)/.test(
    str(params, "result_summary").replace(/\s/g, ""),
  );

const num = (params: Record<string, unknown>, key: string): number =>
  typeof params[key] === "number" ? (params[key] as number) : 0;

export function reduceChat(state: ChatState, action: ChatAction): ChatState {
  switch (action.type) {
    case "userMessage":
      return { ...withEntry(state, { kind: "user", text: action.text }), phase: "busy" };
    case "approvalResolved": {
      const { approved, words } = action;
      const said = words ? withEntry(state, { kind: "user", text: words }) : state;
      return {
        ...withEntry(said, { kind: "approvalResolved", approved }),
        approval: null,
        saidNo: !approved,
        phase: "busy",
      };
    }
    case "questionProgress":
      return state.question
        ? { ...state, question: { ...state.question, answers: action.answers } }
        : state;
    case "questionResolved":
      return {
        ...withEntry(state, {
          kind: "questionResolved",
          lines: action.lines,
          cancelled: action.cancelled,
        }),
        question: null,
        phase: "busy",
      };
    case "note":
      return withEntry(state, { kind: "note", text: action.text });
    case "refused":
      return { ...withEntry(state, { kind: "note", text: action.text }), phase: "idle" };
    case "streamClosed":
      return withEntry(state, { kind: "note", text: COPY.engineGone });
    case "deaconEvent":
      return reduceEvent(state, action.method, action.params);
  }
}

function reduceEvent(s: ChatState, method: string, params: Record<string, unknown>): ChatState {
  switch (method) {
    case "turn.started":
      return { ...s, phase: "busy" };
    case "thinking.delta": {
      const text = (s.thinking?.text ?? "") + str(params, "text");
      return { ...s, thinking: { text, ms: num(params, "ms") } };
    }
    case "message.delta": {
      const streaming = s.streaming + str(params, "text");
      return { ...foldThought(s), streaming, streamingActive: true };
    }
    case "tool.start": {
      const tool = COPY.toolStep(str(params, "tool"), num(params, "agents"));
      const step = withEntry(commit(s), { kind: "tool", tool });
      return { ...step, toKeep: toRemember(params) };
    }
    case "tool.complete":
      if (s.toKeep && str(params, "tool") === "memory" && isSaved(params)) {
        const text = COPY.remembered(s.toKeep);
        return { ...withEntry(s, { kind: "note", text }), toKeep: undefined };
      }
      return params.is_error === true && !s.saidNo
        ? withEntry(s, { kind: "toolError", tool: str(params, "tool") })
        : { ...s, saidNo: false };
    case "approval.request": {
      const tool = str(params, "tool");
      const actionText = str(params, "action");
      const c = withEntry(commit(s), { kind: "approvalAsk", tool, action: actionText });
      const card = str(params, "card");
      return { ...c, phase: "approving", approval: { tool, action: actionText, card } };
    }
    // Every question of the card arrives in one notification, so the stepper
    // is local state; a second card while one is open replaces it, matching
    // the deacon's single pending slot rather than pretending to queue.
    case "question.request": {
      const questionnaire = params.questionnaire as Questionnaire | undefined;
      if (!questionnaire || !Array.isArray(questionnaire.questions)) return s;
      const c = withEntry(commit(s), {
        kind: "questionAsk",
        count: questionnaire.questions.length,
      });
      return { ...c, phase: "questioning", question: { questionnaire, answers: [] } };
    }
    case "message.outbound":
      return withEntry(commit(s), {
        kind: "outbound",
        target: str(params, "target"),
        text: str(params, "text"),
      });
    case "turn.interrupted":
      return {
        ...withEntry(commit(s), { kind: "note", text: "interrupted" }),
        phase: "idle",
        question: null,
      };
    // A finished background job. The Desktop has rendered this since f0c7b4b;
    // the CLI had no case for it at all, so a `regent` user got no proactive
    // report and had to run `regent jobs` on a hunch. Only `finished` is good
    // news — relaying a timed-out or cancelled job as done is the laundering
    // the job note's own text forbids.
    case "job.finished": {
      const label = str(params, "label");
      if (label === "") return s;
      const state = str(params, "state") || "finished";
      return withEntry(commit(s), { kind: "note", text: COPY.jobFinished(label, state) });
    }
    // `/goal`: what the check between two rounds of work found.
    case "goal.progress": {
      const round = COPY.goalProgress(num(params, "turn"), num(params, "of"));
      const note = str(params, "note");
      const text = round[str(params, "state") as keyof typeof round]?.(note);
      return text ? withEntry(commit(s), { kind: "note", text }) : s;
    }
    case "message.complete": {
      // The deacon always sends the authoritative `reply` here (and also streams
      // it via deltas). Commit the reply once, discarding the live preview —
      // falling back to the streamed buffer only if no reply was carried.
      const text = str(params, "reply") || s.streaming;
      const c = foldThought(s);
      if (!text) return { ...c, streaming: "", streamingActive: false };
      const entries = withoutPartial(c.entries, text);
      return {
        ...withEntry({ ...c, entries }, { kind: "assistant", text, final: true }),
        streaming: "",
        streamingActive: false,
      };
    }
    case "turn.usage":
      return {
        ...s,
        contextTokens: num(params, "context_tokens"),
        maxContextTokens: num(params, "max_context_tokens"),
        model: str(params, "model") || s.model,
      };
    case "turn.complete":
      return { ...commit(s), phase: "idle", question: null };
    default:
      return s;
  }
}
