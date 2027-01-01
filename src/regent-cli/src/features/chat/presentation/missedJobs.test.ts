import { expect, test } from "bun:test";
import type { ChatPort } from "@features/chat/domain/chatPort.ts";
import { missedJobs } from "./missedJobs.ts";

test("work that was checked is good news, and what got stuck is not", async () => {
  const row = (id: string, state: string) => ({ id, label: id, state, delivered: false });
  const value = [
    row("missed-a", "succeeded"),
    row("missed-b", "failed"),
    row("missed-c", "running"),
  ];
  const port = { unreportedJobs: async () => ({ ok: true, value }) } as unknown as ChatPort;
  const said: unknown[] = [];
  await missedJobs(port, ({ label, state }) => said.push([label, state]));
  expect(said).toEqual([
    ["missed-a", "finished"],
    ["missed-b", "failed"],
  ]);
});
