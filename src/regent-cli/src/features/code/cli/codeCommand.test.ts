import { expect, spyOn, test } from "bun:test";
import { Readable } from "node:stream";
import type { IRpcClient } from "@shared/kernel/contracts.ts";
import { autoApproveOwnSessions, confirm } from "./codeCommand.ts";

test("--yes answers for our own sessions, but never pays", () => {
  const answered: unknown[] = [];
  let tell = (_: unknown) => {};
  const client = {
    onNotification: (listen: typeof tell) => {
      tell = listen;
      return () => {};
    },
    call: async (method: string, params: unknown) => {
      answered.push([method, params]);
      return { ok: true, value: {} };
    },
  };
  const quiet = [
    spyOn(console, "log").mockImplementation(() => {}),
    spyOn(process.stdout, "write").mockImplementation(() => true),
  ];
  autoApproveOwnSessions(client as unknown as IRpcClient);
  tell({ method: "session.created", params: { session_id: "s" } });
  const ask = (more: object) =>
    tell({ method: "approval.request", params: { session_id: "s", tool: "t", ...more } });
  ask({ action: "cargo test" });
  ask({ action: "a clip, costs about $1.20", spends: true });
  for (const spy of quiet) spy.mockRestore();
  expect(answered).toEqual([
    ["approval.respond", { session_id: "s", approved: true }],
    ["approval.respond", { session_id: "s", approved: false }],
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
