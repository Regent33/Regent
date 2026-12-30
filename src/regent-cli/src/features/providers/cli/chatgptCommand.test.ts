import { expect, test } from "bun:test";
import type { IRpcClient } from "@shared/kernel/contracts.ts";
import { planCommand } from "./chatgptCommand.ts";
import { providersCommand } from "./providersCommand.ts";

/** An engine that answers each call with the next of `replies`. */
function engine(replies: unknown[]): { client: IRpcClient; asked: string[] } {
  const asked: string[] = [];
  const client = {
    call: async (method: string) => {
      asked.push(method);
      const value = replies.shift();
      return value instanceof Error
        ? { ok: false, error: { message: value.message } }
        : { ok: true, value };
    },
  } as unknown as IRpcClient;
  return { client, asked };
}
const now = async (): Promise<void> => {};
const url = "https://auth.openai.com/api/accounts/authorize?a=1&b=2";

test("it opens the page and waits until they are signed in", async () => {
  const { client, asked } = engine([
    { url },
    { signed_in: false, waiting: true },
    { signed_in: true, waiting: true },
    { signed_in: true, waiting: false, who: "me@example.com" },
  ]);
  const opened: string[] = [];
  expect(await planCommand(client, "login", [], async (page) => void opened.push(page), now)).toBe(
    0,
  );
  expect(opened).toEqual([url]);
  expect(asked).toEqual(["chatgpt.sign_in", ...Array(3).fill("chatgpt.status")]);
});

test("without a browser it waits all the same: the address is on the screen", async () => {
  const unsafe = "http://127.0.0.1:1/?state=x"; // what the opener refuses
  const { client } = engine([{ url: unsafe }, { signed_in: true, waiting: false }]);
  expect(await planCommand(client, "login", [], undefined, now)).toBe(0);
});

test("a sign-in that failed is said, and ends", async () => {
  const no = { signed_in: false, waiting: false, error: "You didn't let Regent use your plan." };
  expect(await planCommand(engine([{ url }, no]).client, "login", [], now, now)).toBe(1);
  expect(await planCommand(engine([new Error("locked")]).client, "login", [], now, now)).toBe(1);
});

test("signing out is one request", async () => {
  const { client, asked } = engine([{ signed_in: false, waiting: false }]);
  expect(await planCommand(client, "logout")).toBe(0);
  expect(asked).toEqual(["chatgpt.sign_out"]);
});

test("a provider in use stays, and the engine says why", async () => {
  const { client, asked } = engine([new Error("Your main model runs there."), { removed: true }]);
  expect(await providersCommand(client, ["remove", "mine"])).toBe(1);
  expect(await providersCommand(client, ["remove", "mine"])).toBe(0);
  expect(await providersCommand(client, ["login", "groq"])).toBe(1);
  expect(asked).toEqual(["providers.remove", "providers.remove"]);
});

test("another account is asked for by name, and nothing else is taken", async () => {
  const sent: unknown[] = [];
  const client = {
    call: async (method: string, params: unknown) => {
      sent.push([method, params]);
      return { ok: true, value: { url, signed_in: true, waiting: false } };
    },
  } as unknown as IRpcClient;
  expect(await planCommand(client, "login", ["--another-account"], now, now)).toBe(0);
  expect(sent[0]).toEqual(["chatgpt.sign_in", { another: true }]);
  expect(await planCommand(client, "login", ["--other"], now, now)).toBe(1);
});
