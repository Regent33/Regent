import { COPY } from "@app/config/brand.ts";
import { followCode } from "@features/chat/data/codeFollow.ts";
import type { ChatPort } from "@features/chat/domain/chatPort.ts";
import { firstSighting } from "@features/chat/domain/jobSightings.ts";
import { startingWith } from "@features/chat/domain/oldChat.ts";
import type { Answer, Question, QuestionnaireAnswer } from "@features/chat/domain/questionnaire.ts";
import {
  applyAnswer,
  describeAnswer,
  nextUnanswered,
} from "@features/chat/domain/questionnaire.ts";
import { type ChatState, reduceChat } from "@features/chat/domain/transcript.ts";
import { missedJobs } from "@features/chat/presentation/missedJobs.ts";
import { useFollow } from "@features/chat/presentation/useFollow.ts";
// Chat viewmodel: subscribes deacon events into the transcript reducer and
// exposes the three user actions. All transcript mutation goes through the pure
// reducer; this hook only wires the port and dispatches.
import { useEffect, useReducer, useRef } from "react";

// Redrawing Ink's live region per streaming token thrashes the terminal, and
// you can't stay scrolled up. Delta text is collected and flushed at ~20fps.
const DELTA_FLUSH_MS = 50;
const INVALID_PARAMS = -32602;

export interface ChatViewModel {
  readonly state: ChatState;
  readonly sendPrompt: (text: string) => void;
  readonly interrupt: () => void;
  readonly respond: (approved: boolean, feedback?: string) => void;
  /** The question currently in front of the user, with its 1-based position. */
  readonly pendingQuestion: {
    readonly question: Question;
    readonly step: number;
    readonly total: number;
  } | null;
  /** Record an answer; submits the whole card once the last one is in. */
  readonly answerQuestion: (answer: Answer) => void;
  /** Dismiss the card — the model is told nothing was answered. */
  readonly cancelQuestion: () => void;
  /** Append a local note to the transcript (slash-command output). */
  readonly note: (text: string) => void;
  /** Drop the last `turns` turns from the session (`/undo`, `/retry`). */
  readonly rewind: (turns: number) => Promise<Rewind>;
  /** A `/btw` side question's answer, or why there is none. */
  readonly aside: (text: string) => Promise<string>;
  /** Stage a file for the next message; resolves to why it failed, if it did. */
  readonly attach: (name: string, base64: string) => Promise<string | undefined>;
}

/** `done`: what was typed for the earliest dropped turn. */
export type Rewind =
  | { readonly kind: "done"; readonly typed: string }
  | { readonly kind: "none" }
  | { readonly kind: "failed"; readonly why: string };

/** Turns what was typed into what is sent (`@` references read in), and
 * says what it couldn't do. */
export type Prepare = (text: string) => Promise<{ text: string; problems: string[] }>;
const asTyped: Prepare = async (text) => ({ text, problems: [] });

export function useChat(
  port: ChatPort,
  sessionId: string,
  prepare: Prepare = asTyped,
  before: ChatState["entries"] = [],
): ChatViewModel {
  const [state, dispatch] = useReducer(reduceChat, before, startingWith);
  useFollow(port, state.phase !== "idle", dispatch);
  const deltaBuf = useRef({ method: "", text: "", ms: 0 });
  // What was typed for each turn this chat sent, so /retry resends the words
  // (references read fresh), not the deacon's stored, expanded copy.
  const sent = useRef<string[]>([]);
  // The turn's own event said that it was stopped, so its failed call needn't.
  const stopped = useRef(false);
  // Staged by `/image` and `/paste`; the next message sent takes them all.
  const attached = useRef<string[]>([]);
  const flushTimer = useRef<ReturnType<typeof setTimeout> | null>(null);

  useEffect(() => {
    const flushDeltas = () => {
      if (flushTimer.current) {
        clearTimeout(flushTimer.current);
        flushTimer.current = null;
      }
      const { method, ...params } = deltaBuf.current;
      if (!params.text) return;
      deltaBuf.current = { method: "", text: "", ms: 0 };
      dispatch({ type: "deaconEvent", method, params });
    };

    const code = followCode();
    const unsub = port.onEvent((event) => {
      const sid = event.params.session_id;
      if (typeof sid === "string" && sid !== sessionId) {
        // Other sessions are not this chat's, but a background job or a coding
        // task asks from its own, and nobody else here can answer: the card's
        // number says who waits. It ran out unseen (owner, 2026-12-29).
        const its = code.belongs(event.method, event.params);
        const asks = event.method === "approval.request" || event.method === "question.request";
        if (!its && !asks) return;
        const params = its ? event.params : { ...event.params, elsewhere: true };
        flushDeltas();
        return dispatch({ type: "deaconEvent", method: event.method, params, now: Date.now() });
      }
      if (event.method === "message.delta" || event.method === "thinking.delta") {
        if (event.method !== deltaBuf.current.method) flushDeltas();
        const { text, ms } = event.params;
        deltaBuf.current = {
          method: event.method,
          text: deltaBuf.current.text + (typeof text === "string" ? text : ""),
          ms: typeof ms === "number" ? ms : 0,
        };
        if (!flushTimer.current) flushTimer.current = setTimeout(flushDeltas, DELTA_FLUSH_MS);
        return;
      }
      // Any non-delta event (tool.start, message.complete, …) commits buffered
      // text first so transcript ordering is preserved.
      flushDeltas();
      code.own(event.method, event.params);
      if (event.method === "turn.interrupted") stopped.current = true;
      // The push half of the dedup. Registering ids only on the replay path
      // left this asymmetric with the Desktop it was copied from, which routes
      // both routes through one helper (useJobNotices.ts announce()).
      if (event.method === "job.finished" && !firstSighting(event.params.job_id)) return;
      dispatch({
        type: "deaconEvent",
        method: event.method,
        params: event.params,
        now: Date.now(),
      });
    });

    let live = true;
    void missedJobs(port, (params) => {
      if (live) dispatch({ type: "deaconEvent", method: "job.finished", params });
    });

    return () => {
      live = false;
      if (flushTimer.current) clearTimeout(flushTimer.current);
      flushTimer.current = null;
      deltaBuf.current = { method: "", text: "", ms: 0 };
      unsub();
    };
  }, [port, sessionId]);

  // The transcript shows what was typed; the model gets it prepared. Busy
  // from the first moment, so nothing slips past the queue while a page loads.
  const sendPrompt = (typed: string) => {
    dispatch({ type: "userMessage", text: typed });
    sent.current.push(typed);
    stopped.current = false;
    const files = attached.current.splice(0);
    void prepare(typed)
      .then(({ text, problems }) => {
        for (const p of problems) dispatch({ type: "note", text: `⚠ ${p}` });
        return port.submit(text, files);
      })
      .then((res) => {
        // Backstop: the reply streams via events; surface only an error they
        // didn't carry (mirrors the Go respMsg handling).
        if (res.ok || stopped.current) return;
        // Turned down before a turn began (a bad `/with`): nothing will end it.
        const type = res.error.code === INVALID_PARAMS ? "refused" : "note";
        dispatch({ type, text: COPY.submitError(res.error.message) });
      });
  };

  const interrupt = () => {
    void port.interrupt().then((res) => {
      if (!res.ok) dispatch({ type: "note", text: COPY.cantStop });
    });
  };

  const respond = (approved: boolean, feedback?: string) => {
    dispatch({ type: "approvalResolved", approved, words: feedback });
    void port.respondApproval(approved, feedback, state.approval?.card);
  };

  // Derived, not stored: one `question.request` carries every question, so the
  // stepper is "first one with no answer yet" rather than a counter that can
  // drift out of sync with the answers it indexes.
  const pending = state.question;
  const at = pending ? nextUnanswered(pending.questionnaire, pending.answers) : -1;
  const current = pending && at >= 0 ? pending.questionnaire.questions[at] : undefined;
  const pendingQuestion = current
    ? { question: current, step: at + 1, total: pending?.questionnaire.questions.length ?? 1 }
    : null;

  // Every answer arrives here — the reducer records it, and the port is called
  // exactly once, when the last question is answered. Answers are computed from
  // the state read at call time, so no dispatch-then-read staleness.
  const submit = (answers: QuestionnaireAnswer["answers"], cancelled: boolean) => {
    if (!pending) return;
    const lines = cancelled
      ? []
      : answers.map(([id, answer]) => {
          const q = pending.questionnaire.questions.find((x) => x.id === id);
          return q ? COPY.questionAnswer(q.prompt, describeAnswer(q, answer)) : "";
        });
    dispatch({ type: "questionResolved", lines: lines.filter(Boolean), cancelled });
    void port.respondQuestion({
      questionnaire_id: pending.questionnaire.id,
      answers,
      cancelled,
    });
  };

  const answerQuestion = (answer: Answer) => {
    if (!pending || !current) return;
    const answers = applyAnswer(pending.answers, current.id, answer);
    if (nextUnanswered(pending.questionnaire, answers) === -1) return submit(answers, false);
    dispatch({ type: "questionProgress", answers });
  };

  const cancelQuestion = () => submit([], true);

  const rewind = async (turns: number): Promise<Rewind> => {
    const res = await port.rewind(turns);
    if (!res.ok) return { kind: "failed", why: res.error.message };
    if (!res.value.removed) return { kind: "none" };
    // A resumed chat didn't type the older turns; the stored text stands in.
    const mine = sent.current.length >= turns ? sent.current.splice(-turns)[0] : undefined;
    if (mine === undefined) sent.current = [];
    return { kind: "done", typed: mine ?? res.value.text ?? "" };
  };

  const attach = async (name: string, base64: string) => {
    const res = await port.stage(name, base64);
    if (!res.ok) return res.error.message;
    attached.current.push(res.value.path);
    return undefined;
  };

  const aside = async (text: string) => {
    const res = await port.aside(text);
    return res.ok ? res.value.answer || "(no answer)" : `⚠ /btw: ${res.error.message}`;
  };

  const note = (text: string) => dispatch({ type: "note", text });

  return {
    state,
    sendPrompt,
    interrupt,
    respond,
    pendingQuestion,
    answerQuestion,
    cancelQuestion,
    note,
    rewind,
    attach,
    aside,
  };
}
