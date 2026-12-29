import { expect, test } from "bun:test";
import type { IRpcClient } from "@shared/kernel/contracts.ts";
import { editTask } from "./editTask.ts";

test("only what was given is sent, and nothing without a change", async () => {
  const sent: unknown[] = [];
  const client = {
    call: async (_method: string, params: unknown) => {
      sent.push(params);
      return { ok: true, value: { ok: true } };
    },
  } as unknown as IRpcClient;
  expect(await editTask(client, "task_1", ["Buy", "oat", "milk"])).toBe(0);
  expect(await editTask(client, "task_1", ["--details", "Two bottles"])).toBe(0);
  expect(await editTask(client, "task_1", [])).toBe(1);
  expect(sent).toEqual([
    { id: "task_1", title: "Buy oat milk", body: undefined },
    { id: "task_1", title: undefined, body: "Two bottles" },
  ]);
});
