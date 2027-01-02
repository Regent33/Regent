// The chat transcript reducer — a pure (state, action) → state fold of deacon
// notifications and local user actions. This is the testable heart of the chat
// surface; it mirrors the Go view.go handleNotif semantics exactly so the two
// front-ends behave identically. No I/O, no framework imports.

// brand holds every CLI-facing string; a notice built inline here would be the
// only one on this surface that bypasses the catalog. Pure constants, so the
// "no I/O, no framework imports" rule above still holds.
import { COPY } from "@app/config/brand.ts";
import {
  type ChatPhase,
  type ChatState,
  commit,
  endAll,
  endStep,
  foldThought,
  initialChatState,
  withEntry,
} from "@features/chat/domain/chatState.ts";
import { withoutPartial } from "@features/chat/domain/finalReply.ts";
import type { Questionnaire, QuestionnaireAnswer } from "@features/chat/domain/questionnaire.ts";
import { isSaved, toRemember } from "@features/chat/domain/remembering.ts";
import { stepOf } from "@features/chat/domain/steps.ts";
import type { TranscriptEntry } from "@features/chat/domain/transcriptEntry.ts";
import { actionLines } from "../../../../../shared/contracts/actionLines.ts";

export type { TranscriptEntry } from "@features/chat/domain/transcriptEntry.ts";
export { type ChatPhase, type ChatState, initialChatState };

export type ChatAction =
  | { type: "userMessage"; text: string }
  // `words`: what they typed instead of a plain yes or no.
  | { type: "approvalResolved"; approved: boolean; words?: string | undefined }
  // Recorded per question as the stepper advances; the card stays open.
  | { type: "questionProgress"; answers: QuestionnaireAnswer["answers"] }
  // The whole card is done (submitted or dismissed) and the turn resumes.
  | { type: "questionResolved"; lines: readonly string[]; cancelled: boolean }
  | { type: "note"; text: string }
  // Another engine added these to the chat: a call.
  | { type: "followed"; entries: readonly TranscriptEntry[] }
  // The deacon turned the prompt down: no turn started, so none will end.
  | { type: "refused"; text: string }
  | { type: "streamClosed" }
  // `now`: when it was heard, in ms.
  | { type: "deaconEvent"; method: string; params: Record<string, unknown>; now?: number };

const str = (params: Record<string, unknown>, key: string): string =>
  typeof params[key] === "string" ? (params[key] as string) : "";

const num = (params: Record<string, unknown>, key: string): number =>
  typeof params[key] === "number" ? (params[key] as number) : 0;

export function reduceChat(state: ChatState, action: ChatAction): ChatState {
  switch (action.type) {
    case "userMessage":
      return {
        ...withEntry(state, { kind: "user", text: action.text }),
        phase: "busy",
        cut: false,
      };
    case "approvalResolved": {
      const { approved, words } = action;
      const said = words ? withEntry(state, { kind: "user", text: words }) : state;
      return {
        ...withEntry(said, {
          kind: "approvalResolved",
          approved,
          ...(state.approval ? { what: actionLines(state.approval.action)[0] ?? "" } : {}),
        }),
        approval: null,
        saidNo: !approved,
        askedElsewhere: false,
        phase: state.behind,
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
        askedElsewhere: false,
        phase: state.behind,
      };
    case "note":
      return withEntry(state, { kind: "note", text: action.text });
    case "followed":
      return action.entries.reduce((s, { id: _, ...entry }) => withEntry(s, entry), state);
    case "refused":
      return { ...withEntry(state, { kind: "note", text: action.text }), phase: "idle", cut: true };
    case "streamClosed":
      return withEntry(endAll(state), { kind: "note", text: COPY.engineGone });
    case "deaconEvent":
      return reduceEvent(state, action.method, action.params, action.now);
  }
}

/** A question goes up: over an idle chat, a busy one, or another question. */
const asking = (s: ChatState, params: Record<string, unknown>) => ({
  askedElsewhere: params.elsewhere === true,
  behind:
    params.elsewhere !== true
      ? "busy"
      : s.phase === "idle" || s.phase === "busy"
        ? s.phase
        : s.behind,
});

function reduceEvent(
  s: ChatState,
  method: string,
  params: Record<string, unknown>,
  now?: number,
): ChatState {
  switch (method) {
    case "turn.started":
      return { ...s, phase: "busy", cut: false };
    case "thinking.delta": {
      const text = (s.thinking?.text ?? "") + str(params, "text");
      return { ...s, thinking: { text, ms: num(params, "ms") } };
    }
    case "message.delta": {
      const streaming = s.streaming + str(params, "text");
      return { ...foldThought(s), streaming, streamingActive: true };
    }
    case "tool.start": {
      const raw = str(params, "tool");
      const tool = COPY.toolStep(raw, num(params, "agents"));
      const step = { raw, tool, ...stepOf(params), began: now };
      const c = commit(s);
      return { ...c, running: [...c.running, step], toKeep: toRemember(params) };
    }
    case "tool.complete": {
      const raw = str(params, "tool");
      const end = params.is_error === true ? ("failed" as const) : undefined;
      const done = endStep(s, raw, { end, now, gone: end !== undefined && s.saidNo });
      if (s.toKeep && raw === "memory" && isSaved(params)) {
        const text = COPY.remembered(s.toKeep);
        return { ...withEntry(done, { kind: "note", text }), toKeep: undefined };
      }
      return { ...done, saidNo: false };
    }
    case "approval.request": {
      const tool = str(params, "tool");
      const actionText = str(params, "action");
      const why = str(params, "reason").replace(/\p{Cc}/gu, "\ufffd");
      const ask = { kind: "approvalAsk" as const, tool, action: actionText };
      const c = withEntry(commit(s), why ? { ...ask, why } : ask);
      const card = str(params, "card");
      const approval = { tool, action: actionText, card, why: why || undefined };
      return { ...c, ...asking(s, params), phase: "approving", approval };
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
      const question = { questionnaire, answers: [] };
      return { ...c, ...asking(s, params), phase: "questioning", question };
    }
    case "message.outbound":
      return withEntry(commit(s), {
        kind: "outbound",
        target: str(params, "target"),
        text: str(params, "text"),
      });
    case "code.verify": {
      const passed = params.passed === true;
      return withEntry(s, { kind: "note", text: COPY.codeChecked(passed, str(params, "summary")) });
    }
    case "code.checking":
      return withEntry(s, { kind: "note", text: COPY.codeTried });
    case "code.reverted":
      return withEntry(s, { kind: "note", text: COPY.codeReverted });
    case "turn.interrupted":
      return {
        ...withEntry(endAll(commit(s)), { kind: "note", text: "interrupted" }),
        phase: "idle",
        cut: true,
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
      if (s.askedElsewhere) return { ...commit(s), behind: "idle" };
      return {
        ...endAll(commit(s)),
        phase: "idle",
        question: null,
        cut: str(params, "error") !== "",
      };
    default:
      return s;
  }
}
