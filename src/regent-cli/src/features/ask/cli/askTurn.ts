// What goes into one `regent ask` turn, and how long to wait for it. Split from
// askCommand (file-size rule), and testable without a provider.
import type { IRpcClient } from "@shared/kernel/contracts.ts";

/** How long a silent pipe may hold up a question given on the command line.
 * `git diff` in a big repository needs a moment before it says anything. */
const PIPE_GRACE_MS = 3000;

/**
 * What was piped. A script, a scheduler or an editor often starts Regent with a
 * pipe it never writes to and never closes, so with a question already in hand
 * (`asked`) a silent one isn't waited for: undefined. One that has begun is read
 * to its end.
 */
export async function readPiped(
  asked: boolean,
  input: AsyncIterable<unknown> & { readonly isTTY?: boolean } = process.stdin,
  graceMs = PIPE_GRACE_MS,
): Promise<string | undefined> {
  if (input.isTTY === true) return "";
  const begun = Promise.withResolvers<void>();
  const all = (async () => {
    const chunks: Uint8Array[] = [];
    for await (const chunk of input) {
      begun.resolve();
      chunks.push(chunk as Uint8Array);
    }
    begun.resolve();
    return Buffer.concat(chunks).toString("utf8");
  })();
  if (!asked) return all;
  const silent = await Promise.race([
    begun.promise.then(() => false),
    Bun.sleep(graceMs).then(() => true),
  ]);
  return silent ? undefined : all;
}

/** The words first, then what was piped: `git diff | regent ask "review this"`. */
export const asPrompt = (words: string, piped: string): string =>
  [words, piped.trim() === "" ? "" : piped.trimEnd()].filter(Boolean).join("\n\n");

export type TurnEnd =
  | { readonly kind: "ended" | "timed_out" | "gave_up" }
  | { readonly kind: "failed"; readonly message: string };

interface Turn {
  readonly sessionId: string;
  readonly prompt: string;
  /** 0: as long as it takes. */
  readonly timeoutMs: number;
  /** The turn's last event arrived. */
  readonly finished: Promise<void>;
  /** The run can't go on (an approval could not be answered). */
  readonly gaveUp: Promise<void>;
}

/**
 * Send the prompt and wait for the turn to end. The deacon answers
 * `prompt.submit` only when the turn is over, so that call has no deadline of
 * its own: with one, every answer that took over 30 seconds was reported as
 * failed, and `--timeout` only started counting after the turn had ended.
 */
export async function runTurn(client: IRpcClient, turn: Turn): Promise<TurnEnd> {
  const { sessionId, prompt, timeoutMs, finished, gaveUp } = turn;
  const turnEnd = client
    .call("prompt.submit", { session_id: sessionId, text: prompt }, 0)
    .then(async (sent): Promise<TurnEnd> => {
      if (!sent.ok) return { kind: "failed", message: sent.error.message };
      await finished;
      return { kind: "ended" };
    });
  // The loser of this race must be cleared, or a completed run keeps the
  // process alive until a long --timeout elapses.
  let timer: ReturnType<typeof setTimeout> | undefined;
  const late = new Promise<TurnEnd>((resolve) => {
    if (timeoutMs > 0) timer = setTimeout(() => resolve({ kind: "timed_out" }), timeoutMs);
  });
  const end = await Promise.race([
    turnEnd,
    late,
    gaveUp.then((): TurnEnd => ({ kind: "gave_up" })),
  ]);
  clearTimeout(timer);
  // Cancellation is scoped to this run's session; nothing else is touched.
  if (end.kind === "timed_out") {
    await client.call("turn.interrupt", { session_id: sessionId }, 10_000);
  }
  return end;
}
