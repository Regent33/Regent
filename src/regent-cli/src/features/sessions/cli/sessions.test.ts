import { expect, spyOn, test } from "bun:test";
import { chatId, latestChat, shortIds } from "@features/sessions/data/chats.ts";
import type { IRpcClient } from "@shared/kernel/contracts.ts";
import { sessionsCommand } from "./sessionsCommand.ts";

const chat = (id: string, more: object = {}) => ({
  session_id: id,
  source: "cli",
  model: "m1",
  message_count: 4,
  started_at: 1_000_000,
  title: null,
  ...more,
});
const A = "sess_529a8d144fd245cd9b7bec0476e043f6";
const B = "sess_529a8dff4fd245cd9b7bec0476e043f6";

function engine(chats: unknown[]) {
  const calls: Array<[string, Record<string, unknown>]> = [];
  const call = async (method: string, params: Record<string, unknown>) => {
    calls.push([method, params]);
    const history = [
      { role: "assistant", text: "Hello" },
      { role: "user", text: "Plan my trip to Cebu\nin May" },
    ];
    return { ok: true, value: method === "session.history" ? history : chats };
  };
  return { calls, client: { call } as unknown as IRpcClient };
}

async function run(client: IRpcClient, args: string[]) {
  const out = spyOn(process.stdout, "write").mockImplementation(() => true);
  try {
    const code = await sessionsCommand(client, args);
    return { code, out: out.mock.calls.map((c) => String(c[0])).join("") };
  } finally {
    out.mockRestore();
  }
}

test("each chat has its title or its first words, and only yours are asked for", async () => {
  const { client, calls } = engine([chat(A, { title: "Menu in French" }), chat(B)]);
  const { out } = await run(client, ["list"]);
  expect(out).toContain("Menu in French");
  expect(out).toContain("Plan my trip to Cebu");
  expect(out).not.toContain("in May");
  expect(calls[0]).toEqual(["session.list", { limit: 20, user_facing: true }]);
  // The titled one is not read.
  expect(calls.slice(1)).toEqual([["session.history", { session_id: B }]]);

  await run(client, ["--all", "--limit", "3"]);
  expect(calls.at(-2)).toEqual(["session.list", { limit: 3, user_facing: false }]);
});

test("--json is the engine's own list, whole ids and all", async () => {
  const { client } = engine([chat(A, { title: "Menu" })]);
  expect(JSON.parse((await run(client, ["list", "--json"])).out)).toEqual([
    chat(A, { title: "Menu" }),
  ]);
  expect(JSON.parse((await run(engine([]).client, ["list", "--json"])).out)).toEqual([]);
});

test("a short id is as long as it must be, and opens the chat again", async () => {
  const chats = [chat(A), chat(B)] as never[];
  const short = shortIds(chats);
  expect([...short.values()]).toEqual([A.slice(0, 13), B.slice(0, 13)]);
  const twins = [chat(A), chat(`${A.slice(0, 20)}x`)] as never[];
  expect(new Set(shortIds(twins).values()).size).toBe(2);

  const { client, calls } = engine(chats);
  expect(await chatId(client, short.get(B) ?? "")).toBe(B);
  expect(await chatId(client, "sess_unknown")).toBe("sess_unknown");
  expect(await latestChat(client)).toBe(A);
  expect(calls.at(-1)).toEqual(["session.list", { limit: 1, user_facing: true }]);
});
