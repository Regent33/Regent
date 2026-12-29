import { expect, test } from "bun:test";
import { ownerHarness } from "@app/cli/ownerHarness.ts";
import { err, ok } from "@shared/kernel/result.ts";
import { modelCommand } from "./modelCommand.ts";

type Answers = Parameters<typeof ownerHarness>[0];

async function run(args: string[], answers: Answers) {
  const r = ownerHarness(answers);
  let code = -1;
  await r.io.withClient("", async (client) => {
    code = await modelCommand(client, ["jobs", ...args], r.io);
    return code;
  });
  return { code, calls: r.calls, text: r.lines.join("\n"), errors: r.errors.join("\n") };
}

test("every job says which model does it", async () => {
  const config = ok({ model: { summary: "groq/llama" }, gateway: {} });
  const r = await run([], { "config.get": config });
  expect(r.code).toBe(0);
  expect(r.text).toMatch(/summaries +groq\/llama/);
  expect(r.text).toMatch(/agents +the chat's model/);
  expect(r.text).toMatch(/messaging +the chat's model/);
});

test("a job gets a model of its own, and gives it back", async () => {
  const answers = { "config.set": ok({}), "config.get": ok({ model: {} }) };
  const set = await run(["agents", "groq/llama"], answers);
  expect(set.calls[0]).toEqual(["config.set", { path: "model.agents", value: "groq/llama" }]);
  const back = await run(["agents", "same"], answers);
  expect(back.calls[0]).toEqual(["config.set", { path: "model.agents", value: null }]);
});

test("a wrong job or a refused model changes nothing", async () => {
  expect((await run(["cooking", "groq/llama"], {})).errors).toContain("usage:");
  expect((await run(["agents"], {})).errors).toContain("usage:");
  const refused = err({ code: -32602, message: "with a provider you have set up (groq)" });
  const r = await run(["agents", "nobody/x"], { "config.set": refused as never });
  expect(r.code).toBe(1);
  expect(r.errors).toContain("(groq)");
});
