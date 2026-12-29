import { expect, test } from "bun:test";
import type { IRpcClient } from "@shared/kernel/contracts.ts";
import { ok } from "@shared/kernel/result.ts";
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
