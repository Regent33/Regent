import { describe, expect, test } from "bun:test";
import type { Task } from "@features/kanban/domain/task.ts";
import type { IRpcClient } from "@shared/kernel/contracts.ts";
import { ok } from "@shared/kernel/result.ts";
import { type CardIo, startCard } from "./runCard.ts";

const card = (more: Partial<Task>): Task => ({
  id: "t1",
  title: "Translate the menu",
  description: "",
  status: "in_progress",
  assignee: "cook",
  ...more,
});

function rig(looks: Task[], startable = true) {
  const calls: string[] = [];
  const lines: string[] = [];
  const errors: string[] = [];
  let quit: (() => void) | undefined;
  const client = {
    call: async (method: string) => {
      calls.push(method);
      if (method === "kanban.show") return ok(looks.length > 1 ? looks.shift() : looks[0]);
      return ok({ ok: startable });
    },
  } as unknown as IRpcClient;
  const io: CardIo = {
    line: (s) => lines.push(s),
    error: (s) => errors.push(s),
    wait: async () => quit?.(),
    onQuit: (stop) => {
      quit = lines.includes("quit") ? stop : undefined;
      return () => undefined;
    },
  };
  return { client, io, calls, lines, errors };
}

describe("a card done in the terminal", () => {
  test("shows each step once, then the result and what to do with it", async () => {
    const waits = card({ status: "todo", started: true });
    const r = rig([
      ...Array<Task>(6).fill(waits),
      card({ running: true }),
      card({ running: true, activity: "read_file menu.md" }),
      card({ running: true, activity: "read_file menu.md" }),
      card({ status: "in_review", result: "Nine dishes" }),
    ]);
    expect(await startCard(r.client, "t1", r.io)).toBe(0);
    const said = r.lines.join("\n");
    expect(said).toContain("cook is still busy");
    expect(said.split("read_file menu.md").length).toBe(2);
    expect(said).toContain("Nine dishes");
    expect(said).toContain("regent kanban accept t1");
    expect(said).toContain("regent kanban back t1");
  });

  test("says why it didn't work out", async () => {
    const r = rig([card({ status: "blocked", error: "no key for that model" })]);
    expect(await startCard(r.client, "t1", r.io)).toBe(1);
    expect(r.errors).toEqual(["no key for that model"]);
  });

  test("Ctrl+C stops the card once and waits until it has stopped", async () => {
    const r = rig([
      card({ running: true }),
      card({ running: true }),
      card({ status: "blocked", error: "stopped before it was finished" }),
    ]);
    r.lines.push("quit");
    expect(await startCard(r.client, "t1", r.io)).toBe(1);
    expect(r.calls.filter((c) => c === "kanban.stop")).toHaveLength(1);
    expect(r.lines.at(-1)).toContain("stopped. It is still on the board: t1");
  });

  test("a free agent is not called busy", async () => {
    const waits = card({ status: "todo", started: true });
    const r = rig([waits, waits, card({ status: "in_review", result: "Done" })]);
    expect(await startCard(r.client, "t1", r.io)).toBe(0);
    expect(r.lines.join()).not.toContain("busy");
  });

  test("a card that isn't waiting is left alone", async () => {
    const r = rig([card({ status: "done" })], false);
    expect(await startCard(r.client, "t1", r.io)).toBe(1);
    expect(r.calls).toEqual(["kanban.start"]);
  });
});
