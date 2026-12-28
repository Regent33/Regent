import { expect, test } from "bun:test";
import type { IRpcClient } from "@shared/kernel/contracts.ts";
import { modelCheck } from "./modelCheck.ts";

const saying = (answer: unknown) => ({ call: async () => answer }) as unknown as IRpcClient;

test("a key the provider refuses is a failure, in its words", async () => {
  const refused = saying({
    ok: true,
    value: { ok: false, error: "authentication failed (HTTP 401)" },
  });
  expect(await modelCheck(refused, "openrouter/m")).toEqual({
    severity: "fail",
    detail: "openrouter/m: authentication failed (HTTP 401)",
  });
  const answers = saying({ ok: true, value: { ok: true } });
  expect((await modelCheck(answers, "openrouter/m")).severity).toBe("ok");
});
