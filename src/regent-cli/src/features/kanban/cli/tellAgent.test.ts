import { expect, test } from "bun:test";
import type { IRpcClient } from "@shared/kernel/contracts.ts";
import { kanbanCommand } from "./kanbanCommand.ts";

/** An engine that answers `ok` to everything, and keeps what it was asked, but
 * not that the tasks were looked up to find the one that was meant. */
function engine(ok: boolean) {
  const asked: unknown[] = [];
  const call = async (method: string, params: unknown) => {
    if (method !== "kanban.list") asked.push([method, params]);
    return { ok: true, value: { ok } };
  };
  return { asked, client: { call } as unknown as IRpcClient };
}

test("a word reaches the agent at work, and an empty one is not sent", async () => {
  const { asked, client } = engine(true);
  expect(await kanbanCommand(client, ["tell", "task_1", "use", "grams"])).toBe(0);
  expect(asked).toEqual([["kanban.tell", { id: "task_1", text: "use grams" }]]);
  expect(await kanbanCommand(client, ["tell", "task_1"])).toBe(1);
  expect(asked).toHaveLength(1);
});

test("a task nobody works on says so", async () => {
  expect(await kanbanCommand(engine(false).client, ["tell", "task_1", "hello"])).toBe(1);
});
