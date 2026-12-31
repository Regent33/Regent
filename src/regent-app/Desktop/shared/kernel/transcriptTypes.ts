// The transcript's data shapes — split from transcript.ts (the reducer) to
// keep both files small. Import them from transcript.ts, which re-exports.
import type { Questionnaire, QuestionnaireAnswer } from "@/shared/kernel/questionnaire";

export interface ToolCodeDetail {
  readonly kind: "replace" | "write" | "patch";
  readonly path?: string;
  readonly before?: string;
  readonly after?: string;
  readonly patch?: string;
}

/** A file in the artifacts folder that an answer made (the engine's made.rs). */
export interface MadeFile {
  readonly name: string;
  /** Its path in the artifacts folder: `sales/deck.pptx`. */
  readonly rel: string;
  readonly bytes: number;
  readonly kind: "text" | "image" | "other";
}

export type TranscriptItem =
  /** `attachments` are file NAMES sent with this message and `context` is what
   * the editor had open — both shown as chips ABOVE the bubble, never folded
   * into its text: the deacon appends them to the prompt it stores, and
   * replaying that verbatim put plumbing in the user's own words. */
  | {
      readonly kind: "user";
      readonly text: string;
      readonly attachments?: readonly string[];
      readonly context?: string;
      /** True from the echo until its attachments are staged: before that
       * the deacon has no file to serve, so nothing may ask it for one. */
      readonly staging?: boolean;
      /** It never reached the engine, so there is nothing to take back. */
      readonly unsent?: true;
    }
  | { readonly kind: "assistant"; readonly text: string; readonly streaming: boolean; readonly made?: readonly MadeFile[] }
  /** `ms`: how long it took (older chats have none). `live`: still thinking. */
  | { readonly kind: "thinking"; readonly text: string; readonly ms?: number; readonly live?: true }
  | {
      readonly kind: "tool";
      readonly name: string;
      readonly done: boolean;
      readonly isError?: boolean;
      /** Cursor-style disclosure: the file path or `$ command` behind the call. */
      readonly detail?: string;
      /** Line-diff stats when the tool reported them (file_edit/write_file). */
      readonly adds?: number;
      readonly dels?: number;
      /** The number a command failed with. */
      readonly exit?: number;
      /** Bounded source/patch supplied to an edit tool; collapsed in the UI. */
      readonly code?: ToolCodeDetail;
    }
  /** One-line code-flow status (verify passed/failed, tree reverted). */
  | {
      readonly kind: "notice";
      readonly text: string;
      readonly tone: "ok" | "warn";
      /** Ends one round of a `/goal`: the reply above it stays. */
      readonly round?: true;
    }
  | {
      readonly kind: "approval";
      /** Which card this is, to the engine: an answer names it. */
      readonly card?: string;
      /** The session that asks, when it is a coding session of this chat. */
      readonly session?: string;
      readonly tool: string;
      readonly action: string;
      readonly reason: string;
      /** `lapsed`: nobody answered in time. */
      readonly resolved?: "approved" | "denied" | "lapsed";
    }
  /** A structured `ask_user` card. One request carries EVERY question, so the
   * "1 of 3" stepper walks `questionnaire.questions` in the card's own state;
   * `answered` is stamped once, when the whole card is submitted or dismissed,
   * and turns the card into its own scrollback summary. */
  | {
      readonly kind: "question";
      readonly questionnaire: Questionnaire;
      readonly session?: string;
      readonly answered?: QuestionnaireAnswer;
    }
  /** `why`: the engine's name for it, and `about` whose key or which number:
   * the App says those in the owner's language. */
  | { readonly kind: "error"; readonly message: string; readonly why?: string; readonly about?: string };

export interface TranscriptState {
  readonly items: readonly TranscriptItem[];
  /** A turn is in flight (composer shows stop, not send). */
  readonly busy: boolean;
  /** How the last turn ended: with an answer, cut off (Stop, an error), or by a
   * new message that takes its place. */
  readonly end?: "done" | "cut" | "barge";
}

export type ChatEvent =
  | { readonly type: "reset" }
  /** Back in a chat that went on while another page was open. */
  | { readonly type: "back"; readonly state: TranscriptState }
  | { readonly type: "seeded"; readonly items: readonly TranscriptItem[] }
  /** Another engine added these to the chat: a call. */
  | { readonly type: "followed"; readonly items: readonly TranscriptItem[] }
  /** The engine took the message at `at` back, and all that followed. */
  | { readonly type: "rewound"; readonly at: number }
  | {
      readonly type: "submitted";
      readonly text: string;
      readonly attachments?: readonly string[];
      readonly context?: string;
    }
  | { readonly type: "delta"; readonly text: string }
  | { readonly type: "thinking"; readonly text: string; readonly ms?: number }
  | { readonly type: "reply"; readonly text: string }
  | {
      readonly type: "tool-start";
      readonly name: string;
      readonly detail?: string;
      readonly code?: ToolCodeDetail;
    }
  | {
      readonly type: "tool-end";
      readonly name: string;
      readonly isError?: boolean;
      readonly exit?: number;
      readonly detail?: string;
      readonly adds?: number;
      readonly dels?: number;
    }
  | { readonly type: "notice"; readonly text: string; readonly tone: "ok" | "warn"; readonly round?: true }
  | { readonly type: "approval"; readonly tool: string; readonly action: string; readonly reason: string; readonly card?: string; readonly session?: string }
  | { readonly type: "approval-resolved"; readonly approved: boolean }
  | { readonly type: "question"; readonly questionnaire: Questionnaire; readonly session?: string }
  | { readonly type: "question-resolved"; readonly answer: QuestionnaireAnswer }
  /** `notice` ends the turn with a quiet line instead of a red error — what a
   * deliberate interruption deserves. `error` still means something failed. */
  | { readonly type: "ended"; readonly error?: string; readonly why?: string; readonly about?: string; readonly notice?: string; readonly barge?: true; readonly made?: readonly MadeFile[] }
  /** `unsent`: the words of the message that didn't get out. */
  | { readonly type: "failed"; readonly message: string; readonly unsent?: string }
  /** The message carrying `names` is on disk: its attachments become the
   * staged `paths` (or stay names when the upload failed) and staging ends. */
  | { readonly type: "staged"; readonly names: readonly string[]; readonly paths?: readonly string[] };
