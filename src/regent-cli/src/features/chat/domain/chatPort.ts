// The chat feature's outbound port — what the viewmodel needs from the world,
// expressed without naming the transport. The RPC implementation lives in data/.
import type { QuestionnaireAnswer } from "@features/chat/domain/questionnaire.ts";
import type { Usage } from "@features/insights/domain/usageReport.ts";
import type { JobRow } from "@features/jobs/domain/liveJobs.ts";
import type { RpcFailure, RpcNotification } from "@shared/kernel/contracts.ts";
import type { Result } from "@shared/kernel/result.ts";
import type { Budget } from "../../../../../shared/contracts/contextShare.ts";
import type { Followed, FollowedRow } from "../../../../../shared/contracts/followChat.ts";

export interface UnreportedJob extends JobRow {
  readonly delivered?: boolean;
}

/** What `session.rewind` did: `removed` false when there weren't that many
 * turns; `text` is the first dropped message as the deacon stored it. */
export interface Rewound {
  readonly removed: boolean;
  readonly text?: string;
}

/** Where `attachment.put` staged a file, for the next prompt to cite. */
export interface Staged {
  readonly path: string;
  readonly bytes: number;
}

/** One file the last turn changed, and what `session.rollback` undoes. */
export interface TurnChange {
  readonly path: string;
  readonly change: "modified" | "created" | "deleted" | "unchanged";
}

/** What became of `/compact`; the tokens before and after. */
export interface Compacted {
  readonly compacted: boolean;
  readonly before?: number;
  readonly after?: number;
}

export interface ChatPort {
  /** Submit a prompt, with any staged files; resolves when the turn ends
   *  (no client-side timeout). */
  submit(text: string, attachments?: readonly string[]): Promise<Result<unknown, RpcFailure>>;
  /** `/btw`: a side question about this conversation, answered even while a
   *  turn runs, with no tools; nothing is saved. */
  aside(text: string): Promise<Result<{ answer: string }, RpcFailure>>;
  /** Stage a file (`/image`, `/paste`) for the next prompt to carry. */
  stage(name: string, base64: string): Promise<Result<Staged, RpcFailure>>;
  /** Interrupt the in-flight turn. */
  interrupt(): Promise<Result<unknown, RpcFailure>>;
  /** Answer a pending approval request. `feedback` rides a denial: the
   *  deny-reason for a tool gate, or the free-text answer to `ask_user`. */
  respondApproval(
    approved: boolean,
    feedback?: string,
    card?: string,
  ): Promise<Result<unknown, RpcFailure>>;
  /** Answer a pending structured question card. Separate from `respondApproval`
   *  because the answer is typed: a JSON blob stuffed into `feedback` would
   *  reach the model as a string it has to re-parse. */
  respondQuestion(answer: QuestionnaireAnswer): Promise<Result<unknown, RpcFailure>>;
  /** Drop the session's last `turns` turns (`/undo`, `/retry`). */
  rewind(turns: number): Promise<Result<Rewound, RpcFailure>>;
  /** `/steer`: words for the running turn, read before its next step.
   *  `heard` false: no turn is running. With `toGoal` (`/subgoal`) they are
   *  part of the running goal too, and `heard` false: there is none. */
  steer(text: string, toGoal?: boolean): Promise<Result<{ heard: boolean }, RpcFailure>>;
  /** `/branch`: a copy of this chat as it is saved now. */
  branch(): Promise<Result<{ session_id: string; title: string | null }, RpcFailure>>;
  /** The files `/rollback` would put back; with `apply`, puts them back. */
  rollback(apply: boolean): Promise<Result<{ changes: TurnChange[] }, RpcFailure>>;
  contextBudget(): Promise<Result<Budget, RpcFailure>>;
  /** Sums up the older part of this chat now. */
  compact(): Promise<Result<Compacted, RpcFailure>>;
  /** Tokens and price of this chat, today and the last seven days (`/usage`). */
  usage(): Promise<Result<Usage, RpcFailure>>;
  /** Moves this chat's work to another folder (`/worktree`). */
  workIn(root: string): Promise<Result<{ root: string }, RpcFailure>>;
  /** What came into this chat after the row `after`: a call has its own engine. */
  since(after: number, seen: number): Promise<Result<Followed<FollowedRow>, RpcFailure>>;
  /** Subscribe to deacon turn events; returns an unsubscribe function. */
  onEvent(handler: (event: RpcNotification) => void): () => void;
  /** Background jobs that finished while nobody was listening. `job.finished`
   *  is a best-effort push held in client state, so a restart loses it; the
   *  ledger keeps the news until a turn actually carries it. */
  unreportedJobs(): Promise<Result<UnreportedJob[], RpcFailure>>;
}
