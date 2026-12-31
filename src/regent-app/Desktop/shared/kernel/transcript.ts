// Pure transcript state for one chat session — the reducer the Chat surface
// renders from. Domain imports nothing from infrastructure: the deacon's wire
// events (message.delta/complete, turn.*, tool.start/complete,
// approval.request, question.request) are mapped into ChatEvent by the
// viewmodel at the boundary.
import type { ChatEvent, ToolCodeDetail, TranscriptItem, TranscriptState } from "@/shared/kernel/transcriptTypes";

export type {
  ChatEvent,
  MadeFile,
  ToolCodeDetail,
  TranscriptItem,
  TranscriptState,
} from "@/shared/kernel/transcriptTypes";

export const emptyTranscript: TranscriptState = { items: [], busy: false };

const sealStreaming = (items: readonly TranscriptItem[]): TranscriptItem[] =>
  items.map((i) => {
    if (i.kind === "assistant" && i.streaming) return { ...i, streaming: false };
    if (i.kind === "thinking" && i.live) return { kind: "thinking", text: i.text, ms: i.ms };
    return i;
  });

/** Index just past the last user item, or past a goal's last finished round:
 * the current turn's start. */
const turnStart = (items: readonly TranscriptItem[]): number => {
  for (let i = items.length - 1; i >= 0; i--) {
    const item = items[i];
    if (item.kind === "user" || (item.kind === "notice" && item.round)) return i + 1;
  }
  return 0;
};

/** How many lines a patch adds or takes away; the engine doesn't count them. */
export const lines = (code: ToolCodeDetail | undefined, sign: string): number | undefined =>
  code?.patch?.split("\n").filter((line) => line.startsWith(sign)).length;

/** The step went on without an answer (the engine waits two minutes), so what
 * it asked can't be answered any more. */
const lapse = (items: readonly TranscriptItem[], tool?: string): TranscriptItem[] =>
  items.map((i) =>
    i.kind === "approval" && i.resolved === undefined && (tool === undefined || i.tool === tool) ? { ...i, resolved: "lapsed" } : i,
  );

/** Apply one event. Deltas accumulate into a trailing streaming item; a tool
 * row in between starts a fresh one (per-step separation). `reply` carries
 * the WHOLE turn's final text, so it replaces every assistant fragment of the
 * current turn (thinking/tool rows stay). Errors surface verbatim. */
export function reduceTranscript(state: TranscriptState, event: ChatEvent): TranscriptState {
  switch (event.type) {
    case "reset":
      return emptyTranscript;
    case "back":
      return event.state;
    case "seeded":
      // Stored history replaces an EMPTY transcript only — a seed arriving
      // after the user already typed must never clobber live turns.
      if (state.items.length > 0) return state;
      return { ...state, items: [...event.items] };
    case "followed":
      return { ...state, items: [...state.items, ...event.items] };
    case "rewound":
      return { ...state, items: state.items.slice(0, event.at) };
    case "submitted":
      return {
        items: [
          ...sealStreaming(state.items),
          {
            kind: "user",
            text: event.text,
            attachments: event.attachments,
            context: event.context,
            ...(event.attachments !== undefined && event.attachments.length > 0 ? { staging: true } : {}),
          },
        ],
        busy: true,
      };
    case "staged": {
      // Matched by its names (unique: each carries an id), newest first.
      const { names, paths } = event;
      const items = [...state.items];
      for (let i = items.length - 1; i >= 0; i--) {
        const it = items[i];
        if (it.kind !== "user" || it.staging !== true) continue;
        const carried = it.attachments ?? [];
        if (carried.length !== names.length || !carried.every((name, k) => name === names[k])) continue;
        items[i] = {
          kind: "user",
          text: it.text,
          attachments: paths?.length === names.length ? paths : carried,
          ...(it.context === undefined ? {} : { context: it.context }),
        };
        break;
      }
      return { ...state, items };
    }
    case "delta": {
      const last = state.items.at(-1);
      if (last?.kind === "assistant" && last.streaming) {
        return {
          ...state,
          items: [
            ...state.items.slice(0, -1),
            { kind: "assistant", text: last.text + event.text, streaming: true },
          ],
        };
      }
      return {
        ...state,
        items: [...sealStreaming(state.items), { kind: "assistant", text: event.text, streaming: true }],
      };
    }
    case "thinking": {
      const last = state.items.at(-1);
      const grows = last?.kind === "thinking" && last.live;
      const before = grows ? state.items.slice(0, -1) : sealStreaming(state.items);
      const text = (grows ? last.text : "") + event.text;
      return { ...state, items: [...before, { kind: "thinking", text, ms: event.ms, live: true }] };
    }
    case "reply": {
      const start = turnStart(state.items);
      const kept = [
        ...state.items.slice(0, start),
        ...sealStreaming(state.items.slice(start)).filter((i) => i.kind !== "assistant"),
      ];
      return { ...state, items: [...kept, { kind: "assistant", text: event.text, streaming: false }] };
    }
    case "tool-start":
      // A tool call means the assistant text before it is finished — seal it so
      // it stops showing its streaming loader (only the LAST assistant item that
      // is still receiving deltas should ever spin).
      return {
        ...state,
        items: [
          ...sealStreaming(state.items),
          { kind: "tool", name: event.name, done: false, detail: event.detail, code: event.code },
        ],
      };
    case "tool-end": {
      const items = lapse(state.items, event.name);
      for (let i = items.length - 1; i >= 0; i--) {
        const it = items[i];
        if (it.kind === "tool" && it.name === event.name && !it.done) {
          // The result's disclosure (path + line stats) beats the args guess.
          items[i] = {
            ...it,
            done: true,
            isError: event.isError,
            exit: event.exit,
            detail: event.detail ?? it.detail,
            adds: event.adds ?? (event.isError ? undefined : lines(it.code, "+")),
            dels: event.dels ?? (event.isError ? undefined : lines(it.code, "-")),
          };
          break;
        }
      }
      return { ...state, items };
    }
    case "notice":
      return {
        ...state,
        items: [...sealStreaming(state.items), { kind: "notice", text: event.text, tone: event.tone, ...(event.round ? { round: true as const } : {}) }],
      };
    case "approval":
      return {
        ...state,
        items: [
          ...sealStreaming(state.items),
          { kind: "approval", tool: event.tool, action: event.action, reason: event.reason, ...(event.card === undefined ? {} : { card: event.card }), ...(event.session === undefined ? {} : { session: event.session }) },
        ],
      };
    case "approval-resolved": {
      const items = [...state.items];
      for (let i = items.length - 1; i >= 0; i--) {
        const it = items[i];
        if (it.kind === "approval" && it.resolved === undefined) {
          items[i] = { ...it, resolved: event.approved ? "approved" : "denied" };
          break;
        }
      }
      return { ...state, items };
    }
    case "question":
      return {
        ...state,
        items: [
          ...sealStreaming(state.items),
          { kind: "question", questionnaire: event.questionnaire, ...(event.session === undefined ? {} : { session: event.session }) },
        ],
      };
    case "question-resolved": {
      // Matched by id, not just "the last open card": a late answer to a card
      // that already timed out would otherwise put its words in a NEWER
      // question's mouth.
      const items = [...state.items];
      for (let i = items.length - 1; i >= 0; i--) {
        const it = items[i];
        if (
          it.kind === "question" &&
          it.answered === undefined &&
          it.questionnaire.id === event.answer.questionnaire_id
        ) {
          items[i] = { ...it, answered: event.answer };
          break;
        }
      }
      return { ...state, items };
    }
    case "ended": {
      const sealed = lapse(sealStreaming(state.items)).map(
        (i): TranscriptItem => (i.kind === "tool" && !i.done ? { ...i, done: true } : i),
      );
      // What the turn made belongs to its last answer.
      const last = event.made === undefined ? -1 : sealed.findLastIndex((i) => i.kind === "assistant");
      const answer = sealed[last];
      if (answer?.kind === "assistant" && last > sealed.findLastIndex((i) => i.kind === "user")) sealed[last] = { ...answer, made: event.made };
      if (event.error) sealed.push({ kind: "error", message: event.error, ...(event.why === undefined ? {} : { why: event.why, about: event.about }) });
      else if (event.notice) sealed.push({ kind: "notice", text: event.notice, tone: "ok" });
      const cut = event.error !== undefined || event.notice !== undefined;
      return { items: sealed, busy: false, end: event.barge ? "barge" : cut ? "cut" : "done" };
    }
    case "failed": {
      // Staging is not touched: the one that was uploading ends it with its own
      // `staged` (useChatSubmit).
      const items = [...sealStreaming(state.items)];
      const at = event.unsent === undefined ? -1 : items.findLastIndex((i) => i.kind === "user" && i.text === event.unsent);
      const item = items[at];
      if (item?.kind === "user") items[at] = { ...item, unsent: true };
      return { items: [...items, { kind: "error", message: event.message }], busy: false, end: "cut" };
    }
  }
}
