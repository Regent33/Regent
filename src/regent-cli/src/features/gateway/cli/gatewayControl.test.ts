// The terminal asks the engine about the gateway and says what it hears. A
// stand-in answers here; the real engine and a real gateway are in
// regent-deacon/tests/gateway_live.
import { afterEach, beforeEach, expect, type Mock, spyOn, test } from "bun:test";
import type { IRpcClient } from "@shared/kernel/contracts.ts";
import { type GatewayStatus, gatewayControl, inWords } from "./gatewayControl.ts";

const RUNNING: GatewayStatus = {
  state: "running",
  pid: 42,
  apps: ["telegram", "slack"],
  address: "http://127.0.0.1:7878",
  trouble: null,
  at_login: false,
  model: null,
  answers_with: "groq/llama",
};

let spies: Mock<typeof process.stdout.write>[] = [];
beforeEach(() => {
  spies = [spyOn(process.stdout, "write"), spyOn(process.stderr, "write")];
  for (const spy of spies) spy.mockReturnValue(true);
});
afterEach(() => {
  for (const spy of spies) spy.mockRestore();
});

async function run(words: string[], answer: Partial<GatewayStatus> = {}) {
  const calls: [string, unknown][] = [];
  const call = async (method: string, params: unknown) => {
    calls.push([method, params]);
    return { ok: true, value: { ...RUNNING, ...answer } };
  };
  const code = await gatewayControl({ call } as unknown as IRpcClient, words, "/bin/regent");
  const said = spies.flatMap((spy) => spy.mock.calls.map(([text]) => String(text))).join("");
  return { code, calls, said };
}

test("each word is the switch the App has", async () => {
  const changes: [string, unknown][] = [
    ["start", { on: true }],
    ["stop", { on: false }],
    ["enable", { at_login: true, launcher: "/bin/regent" }],
    ["disable", { at_login: false, on: false }],
  ];
  for (const [word, change] of changes)
    expect((await run([word])).calls).toEqual([["gateway.set", change]]);
  expect((await run(["status"])).calls).toEqual([["gateway.status", {}]]);
});

test("status names the process, the apps, the address and the model", async () => {
  const { code, said } = await run(["status"]);
  expect(code).toBe(0);
  for (const part of ["pid 42", "telegram, slack", "7878/webhook", "groq/llama", "same as in"])
    expect(said).toContain(part);
});

test("a start that failed says why and is a failure", async () => {
  const trouble = { code: "refused", app: "telegram", detail: "Unauthorized (401)" };
  const { code, said } = await run(["start"], { state: "failed", pid: null, apps: [], trouble });
  expect(code).toBe(1);
  expect(said).toContain("telegram refused the key you saved");
  expect(said).toContain("Unauthorized");
  expect(inWords({ code: "something new", app: null, detail: "" })).toBe("it ended by itself");
});

test("the chats get a model of their own, or the App's again", async () => {
  const own = await run(["model", "groq/other"], { model: "groq/other" });
  expect(own.calls[0]).toEqual(["config.set", { path: "gateway.model", value: "groq/other" }]);
  expect(own.said).toContain("groq/other");
  const same = await run(["model", "same"]);
  expect(same.calls[0]).toEqual(["config.set", { path: "gateway.model", value: null }]);
  expect(same.said).toContain("the App's model, ");
  expect((await run(["model"])).calls).toEqual([["gateway.status", {}]]);
});
