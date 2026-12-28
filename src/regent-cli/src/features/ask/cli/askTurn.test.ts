// The two ways `regent ask` stood still or gave up on its own (live, 2026-12-23).
import { expect, test } from "bun:test";
import type { IRpcClient } from "@shared/kernel/contracts.ts";
import { asPrompt, readPiped, runTurn } from "./askTurn.ts";

const never = new Promise<void>(() => {});

/** A deacon whose `prompt.submit` answers with `reply`, or not at all. */
function deacon(reply?: { ok: boolean; error?: { message: string } }) {
  const calls: Array<{ method: string; timeoutMs: number | undefined }> = [];
  const client = {
    call: (method: string, _params: unknown, timeoutMs?: number) => {
      calls.push({ method, timeoutMs });
      if (method !== "prompt.submit") return Promise.resolve({ ok: true, value: {} });
      return reply ? Promise.resolve(reply) : never;
    },
  } as unknown as IRpcClient;
  return { client, calls };
}
const turn = { sessionId: "s", prompt: "q", timeoutMs: 0, finished: Promise.resolve() };

test("a long answer is waited for: the prompt is sent with no deadline of its own", async () => {
  const { client, calls } = deacon({ ok: true });
  expect(await runTurn(client, { ...turn, gaveUp: never })).toEqual({ kind: "ended" });
  // The deacon replies when the turn ends; 0 opts out of the 30 s default.
  expect(calls).toEqual([{ method: "prompt.submit", timeoutMs: 0 }]);
});

test("--timeout stops a turn that is still running", async () => {
  const { client, calls } = deacon();
  const end = await runTurn(client, { ...turn, timeoutMs: 20, finished: never, gaveUp: never });
  expect(end).toEqual({ kind: "timed_out" });
  expect(calls.map((c) => c.method)).toEqual(["prompt.submit", "turn.interrupt"]);
});

test("a refused prompt is a failure even when the turn's last event came first", async () => {
  const { client } = deacon({ ok: false, error: { message: "out of credits" } });
  const end = await runTurn(client, { ...turn, gaveUp: never });
  expect(end).toEqual({ kind: "failed", message: "out of credits" });
});

test("an approval that could not be answered ends the run", async () => {
  const { client } = deacon();
  const end = await runTurn(client, { ...turn, finished: never, gaveUp: Promise.resolve() });
  expect(end).toEqual({ kind: "gave_up" });
});

test("a pipe that stays open and silent does not hold up a question already given", async () => {
  const silent = new ReadableStream<Uint8Array>();
  expect(await readPiped(true, silent)).toBeUndefined();
  const text = new Blob(["from a pipe"]).stream();
  expect(await readPiped(false, text)).toBe("from a pipe");
  expect(await readPiped(true, new Blob(["both"]).stream())).toBe("both");
});

// `git diff | regent ask "review this"`: a big repository takes its time.
test("a slow pipe is read to its end once it has begun", async () => {
  const slow = new ReadableStream<Uint8Array>({
    async start(to) {
      const say = (text: string) => to.enqueue(new TextEncoder().encode(text));
      await Bun.sleep(60);
      say("diff --git ");
      await Bun.sleep(150);
      say("a b");
      to.close();
    },
  });
  expect(await readPiped(true, slow, 100)).toBe("diff --git a b");
});

test("the words come first, then what was piped", () => {
  expect(asPrompt("review this", " M a.ts\n+ x\n")).toBe("review this\n\n M a.ts\n+ x");
  expect(asPrompt("", "what is this\n")).toBe("what is this");
  expect(asPrompt("hello", " \n")).toBe("hello");
  expect(asPrompt("", "")).toBe("");
});
