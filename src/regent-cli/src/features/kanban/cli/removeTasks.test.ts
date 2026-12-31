import { expect, test } from "bun:test";
import type { IRpcClient } from "@shared/kernel/contracts.ts";
import { ok } from "@shared/kernel/result.ts";
import { kanbanCommand } from "./kanbanCommand.ts";
import { clearBoard, removeTasks } from "./removeTasks.ts";

function board(ids: string[], busy: string[] = []) {
  const left = new Set(ids);
  const client = {
    call: async (method: string, { id }: { id?: string } = {}) => {
      if (method === "kanban.list") return ok([...left].map((id) => ({ id })));
      return ok({ ok: id !== undefined && !busy.includes(id) && left.delete(id) });
    },
  } as unknown as IRpcClient;
  return { client, left };
}

test("several go at once, and one that can't is named", async () => {
  const some = board(["a", "b", "c"]);
  expect(await removeTasks(some.client, ["a", "c"])).toBe(0);
  expect([...some.left]).toEqual(["b"]);
  expect(await removeTasks(board(["a", "b"], ["b"]).client, ["a", "b"])).toBe(1);
});

test("the whole board goes only when the words are typed", async () => {
  const no = board(["a", "b"]);
  expect(await clearBoard(no.client, [], async () => "yes")).toBe(1);
  expect(no.left.size).toBe(2);
  const yes = board(["a", "b"]);
  expect(await clearBoard(yes.client, [], async () => " Delete all ")).toBe(0);
  expect(yes.left.size).toBe(0);
  const script = board(["a"]);
  expect(await clearBoard(script.client, ["--yes"])).toBe(0);
  expect(script.left.size).toBe(0);
});

test("tasks go into the archive and back, and are found there by their title", async () => {
  const asked: unknown[] = [];
  const client = {
    call: async (method: string, params: Record<string, unknown> = {}) => {
      if (method !== "kanban.list") {
        asked.push([method, params.id]);
        return ok({ ok: true });
      }
      const [id, title] = params.archived
        ? ["task_9", "Logo for the van"]
        : ["task_1", "Order flour"];
      return ok([{ id, title, status: "done", assignee: null, description: "" }]);
    },
  } as unknown as IRpcClient;
  expect(await kanbanCommand(client, ["archive", "Order flour"])).toBe(0);
  expect(await kanbanCommand(client, ["unarchive", "Logo for the van"])).toBe(0);
  expect(asked).toEqual([
    ["kanban.archive", "task_1"],
    ["kanban.unarchive", "task_9"],
  ]);
  expect(await kanbanCommand(client, ["list", "archived"])).toBe(0);
  expect(await kanbanCommand(client, ["archive"])).toBe(1);
});
