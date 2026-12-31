import { expect, test } from "bun:test";
import { goOnWith } from "@features/sessions/data/goOn.ts";
import type { IRpcClient } from "@shared/kernel/contracts.ts";
import { ago } from "@shared/ui/time.ts";

const NOW = new Date(2026, 11, 31, 14, 0).getTime();
const at = (day: number, hour: number) => new Date(2026, 11, day, hour).getTime() / 1000;

test("says it as a person would", () => {
  const said = [at(31, 14), at(31, 13), at(31, 2), at(30, 23), at(27, 9), at(1, 9)];
  expect(said.map((epoch) => ago(epoch, NOW))).toEqual([
    "just now",
    "an hour ago",
    "12 hours ago",
    "yesterday",
    "Sunday",
    "2026-12-01",
  ]);
});

test("the last three chats, with where a job of theirs stopped", async () => {
  const chat = (session_id: string, title: string, last_activity_at: number) => ({
    ...{ session_id, title, last_activity_at, source: "cli", model: "m", message_count: 4 },
    started_at: at(1, 1),
  });
  const answers: Record<string, unknown> = {
    "session.list": [
      { ...chat("s0", "Empty", at(31, 13)), message_count: 0 },
      chat("s1", "Dragon", at(31, 12)),
      chat("s2", "Menu", at(30, 12)),
      chat("s3", "Trip", at(27, 12)),
    ],
    "job.list": [
      { id: "j1", parent_session_id: "s1", state: "interrupted", step: 95, created_at: 20 },
      { id: "j0", parent_session_id: "s1", state: "succeeded", step: 9, created_at: 10 },
      { id: "j2", parent_session_id: "s2", state: "succeeded", step: 4, created_at: 10 },
    ],
  };
  const client = {
    call: async (method: string) => ({ ok: true, value: answers[method] }),
  } as unknown as IRpcClient;
  expect(await goOnWith(client, NOW)).toEqual([
    { id: "s1", name: "Dragon", when: "stopped at step 95, 2 hours ago" },
    { id: "s2", name: "Menu", when: "yesterday" },
    { id: "s3", name: "Trip", when: "Sunday" },
  ]);
  const gone = { call: async () => ({ ok: false, error: { message: "no" } }) };
  expect(await goOnWith(gone as unknown as IRpcClient, NOW)).toEqual([]);
});
