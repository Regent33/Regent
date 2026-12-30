import { expect, spyOn, test } from "bun:test";
import { Readable } from "node:stream";
import type { IRpcClient } from "@shared/kernel/contracts.ts";
import { answerOwnSessions, confirm } from "./codeCommand.ts";

/** What the engine is told when `questions` come up, with nobody (`--yes`) or `ask` answering. */
async function answers(questions: object[], ask?: (question: string) => Promise<string>) {
  const answered: unknown[] = [];
  let tell = (_: unknown) => {};
  const client = {
    onNotification: (listen: typeof tell) => {
      tell = listen;
      return () => {};
    },
    call: async (method: string, params: unknown) => {
      if (method === "approval.respond") answered.push(params);
      return { ok: true, value: {} };
    },
  };
  const quiet = [
    spyOn(console, "log").mockImplementation(() => {}),
    spyOn(process.stdout, "write").mockImplementation(() => true),
  ];
  answerOwnSessions(client as unknown as IRpcClient, ask);
  tell({ method: "session.created", params: { session_id: "s" } });
  for (const more of questions)
    tell({ method: "approval.request", params: { session_id: "s", tool: "t", ...more } });
  await Bun.sleep(1);
  for (const spy of quiet) spy.mockRestore();
  return answered;
}

test("--yes answers for our own sessions, but never pays", async () => {
  const told = await answers([
    { action: "cargo test" },
    { action: "a clip, costs about $1.20", spends: true },
  ]);
  expect(told).toEqual([
    { session_id: "s", approved: true },
    { session_id: "s", approved: false },
  ]);
});

// Without --yes nothing was shown, and the run stood still until the question ran out.
test("without --yes the person at the terminal is asked, with the reason", async () => {
  const typed = ["y", "", "use pnpm"];
  const asked: string[] = [];
  const told = await answers(
    [{ action: "node --test", reason: "Builds can't run there.", spends: true }, {}, {}],
    async (question) => {
      asked.push(question);
      return typed.shift() ?? "";
    },
  );
  expect(asked[0]).toContain("node --test");
  expect(asked[0]).toContain("Builds can't run there.");
  expect(told).toEqual([
    { session_id: "s", approved: true },
    { session_id: "s", approved: false },
    { session_id: "s", approved: false, feedback: "use pnpm" },
  ]);
});

test("a script that closes stdin answers no to the plan, instead of hanging", async () => {
  const quiet = spyOn(process.stdout, "write").mockImplementation(() => true);
  try {
    expect(await confirm("Go?", Readable.from([]))).toBe(false);
    expect(await confirm("Go?", Readable.from(["y\n"]))).toBe(true);
    expect(await confirm("Go?", Readable.from(["no\n"]))).toBe(false);
  } finally {
    quiet.mockRestore();
  }
});
