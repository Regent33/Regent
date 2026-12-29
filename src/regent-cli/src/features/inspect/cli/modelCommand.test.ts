import { describe, expect, test } from "bun:test";
import type { IRpcClient, RpcFailure } from "@shared/kernel/contracts.ts";
import { err, ok, type Result } from "@shared/kernel/result.ts";
import { type ModelIo, modelCommand } from "./inspectCommands.ts";

type Call = { method: string; params: Record<string, unknown> };

function rig(answers: Record<string, Result<unknown, RpcFailure>>) {
  const calls: Call[] = [];
  const lines: string[] = [];
  const errors: string[] = [];
  const client = {
    call: async (method: string, params: Record<string, unknown> = {}) => {
      calls.push({ method, params });
      return answers[method] ?? err({ kind: "rpc", message: `unexpected ${method}` });
    },
    close: async () => undefined,
    onNotification: () => () => undefined,
  } as unknown as IRpcClient;
  const io: ModelIo = { line: (s) => lines.push(s), error: (s) => errors.push(s) };
  return { client, io, calls, lines, errors };
}

const chain = {
  model: "nvidia/nvidia/nemotron-3-ultra-550b-a55b",
  auto_fallback: true,
  summary: "Fallbacks: openrouter/glm (groq/llama skipped: no key (set GROQ_API_KEY))",
};

describe("regent model", () => {
  test("the active model names its provider once", async () => {
    const r = rig({ "model.get": ok(chain) });
    expect(await modelCommand(r.client, [], r.io)).toBe(0);
    expect(r.lines).toEqual(["nvidia/nemotron-3-ultra-550b-a55b"]);
  });

  test("fallback status reads the switch and the chain, and writes nothing", async () => {
    const r = rig({ "model.get": ok({ ...chain, auto_fallback: false }) });
    expect(await modelCommand(r.client, ["fallback", "status"], r.io)).toBe(0);
    expect(r.lines[0]).toBe("automatic fallback: off");
    expect(r.lines[1]).toContain("groq/llama skipped: no key");
    expect(r.calls.map((c) => c.method)).toEqual(["model.get"]);
  });

  test("fallback with no word is status", async () => {
    const r = rig({ "model.get": ok(chain) });
    expect(await modelCommand(r.client, ["fallback"], r.io)).toBe(0);
    expect(r.lines[0]).toBe("automatic fallback: on");
  });

  test("fallback off and on go through the validated config.set, then show the result", async () => {
    for (const word of ["off", "on"]) {
      const r = rig({
        "config.set": ok({ changed: "x", note: "saved" }),
        "model.get": ok({ ...chain, auto_fallback: word === "on" }),
      });
      expect(await modelCommand(r.client, ["fallback", word], r.io)).toBe(0);
      expect(r.calls[0]).toEqual({
        method: "config.set",
        params: { path: "agents_defaults.auto_fallback", value: word === "on" },
      });
      expect(r.lines[0]).toBe(`automatic fallback: ${word}`);
    }
  });

  test("a refused write is said and nothing else is claimed", async () => {
    const r = rig({
      "config.set": err({ kind: "rpc", message: "rejected - this would break config.yaml" }),
    });
    expect(await modelCommand(r.client, ["fallback", "off"], r.io)).toBe(1);
    expect(r.errors).toEqual(["rejected - this would break config.yaml"]);
    expect(r.lines).toEqual([]);
  });

  test("an unknown word prints usage and calls nothing", async () => {
    const r = rig({});
    expect(await modelCommand(r.client, ["fallback", "maybe"], r.io)).toBe(1);
    expect(r.errors[0]).toContain("regent model fallback on|off|status");
    expect(r.calls).toEqual([]);
  });
});

test("effort uses validated config and accepts a return to default", async () => {
  for (const value of ["low", "medium", "high", "xhigh", "max", "ultra", "default"]) {
    const r = rig({ "config.set": ok({}), "config.get": ok({ model: { effort: value } }) });
    expect(await modelCommand(r.client, ["effort", value], r.io)).toBe(0);
    expect(r.calls[0]).toEqual({ method: "config.set", params: { path: "model.effort", value } });
    expect(r.lines[0]).toContain(value);
  }
  const r = rig({ "config.get": ok({}) });
  expect(await modelCommand(r.client, ["effort"], r.io)).toBe(0);
  expect(r.lines[0]).toContain("default");
  expect(await modelCommand(r.client, ["effort", "other"], r.io)).toBe(1);
  expect(r.calls).toHaveLength(1);
});

test("ultra says what it costs, and that it waits while thinking is off", async () => {
  const r = rig({ "config.set": ok({}), "config.get": ok({ model: { effort: "ultra" } }) });
  await modelCommand(r.client, ["effort", "ultra"], r.io);
  expect(r.lines[1]).toContain("slowest and costs the most");
  const off = rig({ "config.get": ok({ model: { effort: "ultra", thinking: false } }) });
  await modelCommand(off.client, ["effort"], off.io);
  expect(off.lines).toEqual(["Reasoning effort: ultra (waiting: thinking is off)"]);
});

describe("regent model fast", () => {
  test("off by default, and saying so asks the model nothing", async () => {
    const r = rig({ "config.get": ok({ model: {} }) });
    expect(await modelCommand(r.client, ["fast"], r.io)).toBe(0);
    expect(r.lines).toEqual(["Fast mode: off"]);
  });
  test("on says what this model does with it", async () => {
    for (const [answer, says] of [
      ["yes", "fast queue"],
      ["tries", "when it has any"],
      ["no", "nothing changes"],
      [undefined, "nothing changes"],
    ] as const) {
      const r = rig({
        "config.set": ok({}),
        "config.get": ok({ model: { fast: true } }),
        "model.get": ok({ model: "m", fast_mode: answer }),
      });
      expect(await modelCommand(r.client, ["fast", "on"], r.io)).toBe(0);
      expect(r.calls[0]?.params).toEqual({ path: "model.fast", value: true });
      expect(r.lines[0]).toBe("Fast mode: on");
      expect(r.lines[1]).toContain(says);
    }
  });
});

describe("regent model thinking", () => {
  test("is on until someone turns it off", async () => {
    const r = rig({ "config.get": ok({}) });
    expect(await modelCommand(r.client, ["thinking"], r.io)).toBe(0);
    expect(r.lines).toEqual(["Thinking: on"]);
    expect(r.calls.map((c) => c.method)).toEqual(["config.get"]);
  });

  test("off says what this model really does", async () => {
    for (const [answer, words] of [
      ["stops", "answers without thinking"],
      ["least", "This model always thinks; Regent asks for the least."],
      ["unknown", "can't tell"],
      [undefined, "can't tell"],
    ] as const) {
      const r = rig({
        "config.set": ok({}),
        "config.get": ok({ model: { effort: "high", thinking: false } }),
        "model.get": ok({ model: "m", without_thinking: answer }),
      });
      expect(await modelCommand(r.client, ["thinking", "off"], r.io)).toBe(0);
      expect(r.calls[0]?.params).toEqual({ path: "model.thinking", value: false });
      expect(r.lines[0]).toBe("Thinking: off");
      expect(r.lines[1]).toContain(words);
      expect(r.lines[2]).toContain("high");
    }
  });

  test("a wrong word calls nothing", async () => {
    const r = rig({});
    expect(await modelCommand(r.client, ["thinking", "maybe"], r.io)).toBe(1);
    expect(r.errors[0]).toContain("regent model thinking [on|off|status]");
    expect(r.calls).toEqual([]);
  });
});
