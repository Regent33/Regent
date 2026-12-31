// ChatPort over the JSON-RPC client, scoped to one session. Method/param shapes
// match the deacon contract the Go CLI uses (chat.go): prompt.submit,
// turn.interrupt, approval.respond.
import type {
  ChatPort,
  Compacted,
  Rewound,
  Staged,
  TurnChange,
  UnreportedJob,
} from "@features/chat/domain/chatPort.ts";
import type { QuestionnaireAnswer } from "@features/chat/domain/questionnaire.ts";
import type { Usage } from "@features/insights/domain/usageReport.ts";
import type { IRpcClient } from "@shared/kernel/contracts.ts";
import type { Budget } from "../../../../../shared/contracts/contextShare.ts";

export function createRpcChatAdapter(client: IRpcClient, sessionId: string): ChatPort {
  return {
    // timeoutMs 0 → no client-side timeout; the turn may run for minutes.
    submit: (text, attachments = []) =>
      client.call(
        "prompt.submit",
        { session_id: sessionId, text, ...(attachments.length > 0 ? { attachments } : {}) },
        0,
      ),
    aside: (text) =>
      client.call<{ answer: string }>("session.aside", { session_id: sessionId, text }, 90_000),
    stage: (name, base64) =>
      client.call<Staged>(
        "attachment.put",
        { session_id: sessionId, name, data_base64: base64 },
        30_000,
      ),
    interrupt: () => client.call("turn.interrupt", { session_id: sessionId }, 10_000),
    respondApproval: (approved, feedback, card) =>
      client.call(
        "approval.respond",
        {
          session_id: sessionId,
          approved,
          ...(feedback ? { feedback } : {}),
          ...(card ? { card } : {}),
        },
        10_000,
      ),
    respondQuestion: (answer: QuestionnaireAnswer) =>
      client.call("question.respond", { session_id: sessionId, answer }, 10_000),
    rewind: (turns) =>
      client.call<Rewound>("session.rewind", { session_id: sessionId, turns }, 10_000),
    steer: (text, toGoal) =>
      client.call<{ heard: boolean }>(
        "session.steer",
        { session_id: sessionId, text, ...(toGoal ? { goal: true } : {}) },
        10_000,
      ),
    branch: () => client.call("session.branch", { session_id: sessionId }, 30_000),
    rollback: (apply) =>
      client.call<{ changes: TurnChange[] }>(
        apply ? "session.rollback" : "session.files",
        { session_id: sessionId },
        30_000,
      ),
    contextBudget: () => client.call<Budget>("context.budget", { session_id: sessionId }, 10_000),
    // The model writes the summary.
    compact: () => client.call<Compacted>("session.compact", { session_id: sessionId }, 330_000),
    usage: () => client.call<Usage>("usage.get", { session_id: sessionId }, 15_000),
    workIn: (root) => client.call("workspace.set", { session_id: sessionId, root }, 30_000),
    since: (after, seen) =>
      client.call("session.history", { session_id: sessionId, after, seen }, 10_000),
    onEvent: (handler) => client.onNotification(handler),
    // Deliberately unscoped by session: a background job outlives the turn that
    // started it, and the deacon delivers its outcome to whichever chat speaks
    // next. Scoping the replay would drop exactly the news a restart lost.
    unreportedJobs: () => client.call<UnreportedJob[]>("job.list", {}, 10_000),
  };
}
