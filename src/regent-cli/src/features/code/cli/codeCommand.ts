import { createInterface } from "node:readline/promises";
// `regent code "<task>"` — the coding harness: a read-only PLAN phase, your
// approval, then edit → per-step verify → revert-to-green on failure. `--yes`
// (or `-y`) runs unattended: it skips the client-side plan confirm AND answers
// the deacon's in-run questions (dangerous shell, file move/copy/delete,
// ask_user) for this command's own sessions. Without it they are asked here.
// `regent code settings` routes to the code-settings surface (auto mode).
import { askOnTerminal } from "@app/cli/askOnTerminal.ts";
import { out, printError, withClient } from "@app/cli/runtime.ts";
import { codeSettingsCommand } from "@features/code/cli/codeSettingsCommand.ts";
import { followSteps } from "@features/code/cli/followSteps.ts";
import type { IRpcClient } from "@shared/kernel/contracts.ts";
import { style } from "@shared/ui/style.ts";

interface PlanResult {
  session_id: string;
  plan: string;
}

interface StartResult {
  session_id: string;
  report: string;
  verify: { passed: boolean; summary: string } | null;
  fix_attempts: number;
  reverted: boolean;
}

// Plan/execute run real agent turns — allow them plenty of time.
const HARNESS_TIMEOUT_MS = 600_000;

export async function codeCommand(profile: string, args: readonly string[]): Promise<number> {
  // `regent code settings [auto on|off]` — view/flip code settings, no task run.
  if (args[0] === "settings") return codeSettingsCommand(profile, args.slice(1));
  const autoApprove = args.includes("--yes") || args.includes("-y");
  const skillIdx = args.indexOf("--skill");
  const skill = skillIdx >= 0 ? args[skillIdx + 1] : undefined;
  if (skillIdx >= 0 && !skill) {
    printError("--skill needs a name (e.g. --skill ponytail)");
    return 1;
  }
  // --review is repeatable: each occurrence names a review skill run as a
  // read-only phase over the resulting diff.
  const review: string[] = [];
  // Only consume real flag positions: with no --skill, skillIdx is -1 and the
  // old unconditional [skillIdx, skillIdx + 1] put 0 in the set — silently
  // dropping the task's first argument (a quoted task vanished entirely).
  const consumed = new Set<number>(skillIdx >= 0 ? [skillIdx, skillIdx + 1] : []);
  for (let i = 0; i < args.length; i++) {
    if (args[i] === "--review") {
      const name = args[i + 1];
      if (!name) {
        printError("--review needs a skill name (e.g. --review code-reviewer)");
        return 1;
      }
      review.push(name);
      consumed.add(i);
      consumed.add(i + 1);
    }
  }
  const task = args
    .filter((a, i) => a !== "--yes" && a !== "-y" && !consumed.has(i))
    .join(" ")
    .trim();
  if (!task) {
    printError(
      'usage: regent code "<task>" [--yes] [--skill <name>] [--review <name>]... | settings [auto on|off]',
    );
    return 1;
  }

  return withClient(profile, async (client: IRpcClient) => {
    // Subscribe BEFORE planning: an ask_user can fire mid-plan, before
    // code.plan returns the session id.
    const unsubscribe = answerOwnSessions(client, autoApprove ? undefined : askOnTerminal);
    const steps = followSteps(client);
    try {
      // Phase 1 — plan (read-only).
      out(style.grey("Planning (read-only)…"));
      const plan = await client.call<PlanResult>("code.plan", { task, skill }, HARNESS_TIMEOUT_MS);
      if (!plan.ok) {
        printError(plan.error.message);
        return 1;
      }
      out(`\n${style.heading("Plan")}`);
      out(plan.value.plan);

      // Approval gate — non-response is a no (never execute by default).
      if (!autoApprove && !(await confirm("\nApprove this plan and execute?"))) {
        out(style.grey("Nothing was changed."));
        if (process.stdin.isTTY) return 0;
        printError("there is no terminal to ask you in: add --yes to run the plan without asking");
        return 1;
      }

      // Phase 2 — execute → verify → revert-on-fail.
      out(style.grey("\nExecuting…"));
      const res = await client.call<StartResult>(
        "code.start",
        { task, plan: plan.value.plan, skill, review },
        HARNESS_TIMEOUT_MS,
      );
      if (!res.ok) {
        printError(res.error.message);
        return 1;
      }

      const r = res.value;
      out(`\n${style.heading("Result")}`);
      out(r.report);
      if (r.verify) {
        const tag = r.verify.passed ? style.pass("✓ verify passed") : style.fail("✗ verify failed");
        const fixes = r.fix_attempts > 0 ? ` (after ${r.fix_attempts} fix attempt(s))` : "";
        out(`\n${tag}${fixes}: ${r.verify.summary}`);
      } else {
        out(style.grey("\n(found no tests to check it with)"));
      }
      if (r.reverted) {
        out(style.warn("↩ reverted to the last green checkpoint"));
      } else if (steps.changed.size > 0) {
        out(style.grey(`\nChanged: ${[...steps.changed].join(", ")}. See it all: git diff`));
      }
      // Non-zero only when a failure was left in place (verify failed and the
      // tree could not be reverted); a reverted failure leaves a clean tree.
      return r.verify && !r.verify.passed && !r.reverted ? 1 : 0;
    } finally {
      unsubscribe();
      steps.stop();
    }
  });
}

/**
 * Answers the deacon's in-run questions: with what the person types to `ask`,
 * or with a yes by itself under `--yes` (no `ask`). Only OUR
 * sessions are ever answered: this one-shot spawns a dedicated deacon, so every
 * `session.created` on it is ours (the plan session, the execute session, and
 * any review sessions) — learned as they're born, plus the execute phase's
 * explicit `code.started`. Requests from any other session id are left for the
 * deacon's own timeout, never blanket-approved. Returns an unsubscribe fn.
 */
export function answerOwnSessions(
  client: IRpcClient,
  ask?: (question: string) => Promise<string>,
): () => void {
  const ours = new Set<string>();
  // One question at a time: two of them can't share a line.
  let turn = Promise.resolve();
  return client.onNotification((n) => {
    const sid = n.params.session_id;
    if (typeof sid !== "string") return;
    if (n.method === "session.created" || n.method === "code.started") {
      ours.add(sid);
      return;
    }
    if (n.method === "approval.request" && ours.has(sid)) {
      const text = (key: string) => (typeof n.params[key] === "string" ? n.params[key] : "");
      const [tool, action] = [text("tool") || "tool", text("action")];
      const { card } = n.params;
      // The handler is synchronous; fire the response and let a failure fall
      // back to the deacon's timeout (no worse than not answering at all).
      const answer = (verdict: object) =>
        void client.call("approval.respond", { session_id: sid, ...verdict, card }, 10_000);
      if (ask) {
        const question = `\n${style.heading(tool)}: ${action}\n${text("reason")}\nOK? [y/N, or say what to do instead] `;
        turn = turn.then(async () => {
          const typed = (await ask(question)).trim();
          const approved = /^y(es)?$/i.test(typed);
          const other = !approved && !/^(no?)?$/i.test(typed);
          answer({ approved, ...(other && { feedback: typed }) });
        });
        return;
      }
      // Paying takes a person who has seen the price.
      const approved = n.params.spends !== true;
      const verdict = approved ? "auto-approved" : "refused, it takes your own yes in a chat";
      out(style.grey(`  ${verdict}: ${tool}: ${truncate(action)}`));
      answer({ approved });
    }
  });
}

/** Collapse whitespace and cap a string for a single-line terminal notice. */
function truncate(s: string, max = 60): string {
  const t = s.replace(/\s+/g, " ").trim();
  return t.length > max ? `${t.slice(0, max - 1)}…` : t;
}

/** Prompt a y/N confirmation on stdin. Anything but y/yes is a no, and so is a
 * stdin that ends unanswered (a script): the question alone waits forever. */
export async function confirm(
  question: string,
  input: NodeJS.ReadableStream = process.stdin,
): Promise<boolean> {
  const rl = createInterface({ input, output: process.stdout });
  const ended = new Promise<string>((resolve) => rl.once("close", () => resolve("")));
  try {
    const answer = await Promise.race([rl.question(`${question} [y/N] `), ended]);
    return /^y(es)?$/i.test(answer.trim());
  } finally {
    rl.close();
  }
}
