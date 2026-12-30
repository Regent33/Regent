// `regent ask` — one question, one answer, exit (plan Phase E).
//
// The whole front door is three forms:
//   regent ask "what changed in this repo today"
//   echo "summarise this" | regent ask
//   git diff | regent ask "review this"
//
// Everything else is behind flags most people never type. The machine contract
// (exit codes, stream discipline, the terminal event) is in ../domain/askRun.ts
// so it can be tested without a provider.
//
// Approvals: without `--yes`, every action that REACHES THE APPROVAL GATE is
// denied and the run continues; with it, all but what costs money is allowed.
// It isn't a read-only mode, a dry run or a sandbox: file writes never reach the
// gate at all (docs/audits/approval-sandbox-boundary-2026-07-31.md §2).

import { parseFlags, unknownFlags } from "@app/cli/args.ts";
import { err, out, printError } from "@app/cli/runtime.ts";
import { COPY } from "@app/config/brand.ts";
import { buildContainer } from "@app/di/container.ts";
import { asPrompt, readPiped, runTurn } from "@features/ask/cli/askTurn.ts";
import {
  ASK_EXIT,
  ASK_INITIAL,
  type AskState,
  askExitCode,
  reduceAsk,
  resolveApproval,
  terminalEvent,
  yesCovers,
} from "@features/ask/domain/askRun.ts";
import { nothingYet } from "@features/inspect/cli/nothingYet.ts";
import { chatId, latestChat } from "@features/sessions/data/chats.ts";

/** This run takes one answer and closes the engine: nothing may be left for later. */
const ONE_ANSWER = ["one_answer"];

const SPEC = {
  json: { type: "boolean" },
  events: { type: "boolean" },
  yes: { type: "boolean" },
  timeout: { type: "string" },
  session: { type: "string" },
  continue: { type: "boolean", alias: "c" },
} as const;

export async function askCommand(profile: string, args: string[]): Promise<number> {
  const bad = unknownFlags(args, SPEC);
  if (bad.length > 0) {
    printError(`unknown option: ${bad.join(" ")}   (regent ask --help)`);
    return ASK_EXIT.usage;
  }
  const { values, positionals } = parseFlags(args, SPEC);
  const words = positionals.join(" ").trim();
  const piped = await readPiped(words !== "");
  if (piped === undefined) {
    err("nothing came through the pipe within 3 seconds, so only your question is asked");
  }
  const prompt = asPrompt(words, piped ?? "");
  if (prompt === "") {
    printError('usage: regent ask "<question>"   (or pipe the question in)');
    return ASK_EXIT.usage;
  }

  const json = values.json === true;
  const events = values.events === true;
  if (json && events) {
    printError("--json and --events are different output modes; pick one");
    return ASK_EXIT.usage;
  }
  const timeoutMs = (() => {
    const raw = typeof values.timeout === "string" ? Number(values.timeout) : Number.NaN;
    return Number.isFinite(raw) && raw > 0 ? raw * 1000 : 0;
  })();
  if (typeof values.timeout === "string" && timeoutMs === 0) {
    printError("--timeout takes a positive number of seconds");
    return ASK_EXIT.usage;
  }

  // Progress and diagnostics go to stderr; the answer owns stdout. Under
  // --events stdout carries NDJSON only, and stderr is reserved for failures
  // before the stream starts.
  const emit = (obj: Record<string, unknown>): void => {
    if (events) out(JSON.stringify(obj));
  };

  let state: AskState = ASK_INITIAL;
  let sessionId = "";
  // A run is not a session: `-c` and `--session` deliberately reuse one, so
  // reporting the session id as the run id would give several runs the same
  // "unique" id. The deacon has no per-turn id yet (tracked), so this identifies
  // the INVOCATION and nothing more.
  const runId = `run_${crypto.randomUUID().replaceAll("-", "").slice(0, 16)}`;
  // Why it failed goes to a person on stderr, and to a program in the document.
  const failed = (error: string, status: AskState["status"] = "failed"): void => {
    printError(error);
    state = { ...state, done: true, status, error };
  };
  const document = (): string => {
    const { answer } = state;
    return JSON.stringify({ ...terminalEvent(state, { runId, sessionId }), answer }, null, 2);
  };
  const unavailable = (error: string): number => {
    failed(error);
    if (json) out(document());
    return ASK_EXIT.unavailable;
  };

  const deps = await buildContainer(profile);
  if (!deps.ok) return unavailable(deps.error.message);
  const { client } = deps.value;
  try {
    const health = await client.call("health", {}, 15_000);
    if (!health.ok) return unavailable(`Regent's engine doesn't answer: ${health.error.message}`);
    if (await nothingYet(client)) {
      return unavailable("no model is set up yet: `regent setup` chooses one");
    }
    // `-c` is the common "keep going" case; `--session <id>` is the scripted
    // one. Both resume; the difference is only how the id is found.
    let resume: string | undefined;
    if (typeof values.session === "string") {
      resume = await chatId(client, values.session);
      if (!resume) return ASK_EXIT.usage;
    } else if (values.continue === true) {
      resume = await latestChat(client);
      if (!resume) return unavailable("there is no earlier chat to go on with");
    }
    const created = resume
      ? await client.call<{ session_id: string }>(
          "session.resume",
          { session_id: resume, capabilities: ONE_ANSWER },
          30_000,
        )
      : await client.call<{ session_id: string }>(
          "session.create",
          { capabilities: ONE_ANSWER },
          30_000,
        );
    if (!created.ok) {
      const { message } = created.error;
      if (resume && message.includes("unknown session")) {
        return unavailable(COPY.noSuchChat(resume));
      }
      return unavailable(message);
    }
    sessionId = created.value.session_id;
    // The session id never goes to answer stdout — a script reading the answer
    // must not have to strip it back out.
    if (events)
      emit({ type: "run.started", schema_version: 1, run_id: runId, session_id: sessionId });
    else if (!json) err(`session ${sessionId}`);

    const gaveUp = Promise.withResolvers<void>();
    const finished = new Promise<void>((resolve) => {
      let printed = 0;
      client.onNotification(({ method, params }) => {
        const before = state;
        state = reduceAsk(state, method, params ?? {});
        // Thinking is private, and comes word by word.
        if (events && method !== "message.delta" && method !== "thinking.delta") {
          // Canonical fields go LAST: a daemon param named `type` or
          // `schema_version` must not be able to overwrite the envelope.
          emit({ ...(params ?? {}), type: method, schema_version: 1, run_id: runId });
        }
        // Stream the answer as it arrives, in the default mode only: --json is
        // one document by construction and --events owns stdout.
        if (!json && !events && state.answer.length > printed) {
          process.stdout.write(state.answer.slice(printed));
          printed = state.answer.length;
        }
        // A headless run never prompts: policy answers, and a no is reported.
        if (state.pendingApproval !== null && before.pendingApproval === null) {
          const { tool, action, card } = state.pendingApproval;
          const covered = yesCovers(state.pendingApproval);
          const approved = covered && values.yes === true;
          state = resolveApproval(state, approved);
          if (events) {
            emit({
              tool,
              action,
              approved,
              type: "approval.decided",
              schema_version: 1,
              run_id: runId,
            });
          } else if (!approved) {
            const fix = covered
              ? "pass --yes to allow it"
              : "it takes your own yes: use regent chat";
            err(`denied: ${tool} (${action}): ${fix}`);
          }
          // NOT fire-and-forget: if this never lands, the deacon stays blocked
          // on the approval and the run waits forever for a completion that
          // cannot come. Failing it here is the only way out.
          void client
            .call("approval.respond", { session_id: sessionId, approved, card }, 15_000)
            .then((r) => {
              if (r.ok) return;
              failed(`could not answer the approval: ${r.error.message}`);
              gaveUp.resolve();
            });
        }
        if (state.done) resolve();
      });
    });

    const end = await runTurn(client, {
      sessionId,
      prompt,
      timeoutMs,
      finished,
      gaveUp: gaveUp.promise,
    });
    // NOT early returns. The event stream has already started, and a consumer
    // must be able to tell a finished-but-failed stream from a process that was
    // cut off mid-write — so these fall through to the single terminal event.
    if (end.kind === "timed_out") {
      failed(`there was no whole answer after ${values.timeout} seconds`, "timed_out");
    }
    if (end.kind === "failed") failed(end.message);
  } finally {
    await client.close();
  }

  if (json) {
    out(document());
  } else if (events) {
    emit(terminalEvent(state, { runId, sessionId }));
  } else {
    // The streaming default can leave a PARTIAL answer on stdout after a
    // failure; scripts that need all-or-nothing use --json.
    if (state.answer !== "" && !state.answer.endsWith("\n")) process.stdout.write("\n");
    if (state.status !== "completed" && !state.error) err("the answer was stopped before its end");
  }
  return askExitCode(state);
}
