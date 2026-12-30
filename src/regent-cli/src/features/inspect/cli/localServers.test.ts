import { describe, expect, test } from "bun:test";
import type { IRpcClient, RpcFailure } from "@shared/kernel/contracts.ts";
import { err, ok, type Result } from "@shared/kernel/result.ts";
import { localCommand, statusLine } from "./localServers.ts";
import type { ModelIo } from "./modelCommand.ts";

const cpp = {
  kind: "llamacpp",
  label: "llama.cpp (local)",
  name: "llama.cpp server",
  provider: null,
  add_as: "llamacpp",
  base_url: "http://localhost:8080",
  running: false,
  models: [],
  start: "llama-server -m <model.gguf>",
  load: null,
};

type Call = { method: string; params: Record<string, unknown> };

/** `local` answers providers.local in turn (the probe before and after a write). */
function rig(local: unknown[][], set: Result<unknown, RpcFailure> = ok({ note: "saved" })) {
  const calls: Call[] = [];
  const lines: string[] = [];
  const errors: string[] = [];
  const client = {
    call: async (method: string, params: Record<string, unknown> = {}) => {
      calls.push({ method, params });
      if (method === "providers.local") return ok(local.shift() ?? []);
      if (method === "config.set") return set;
      return err({ kind: "rpc", message: `unexpected ${method}` });
    },
  } as unknown as IRpcClient;
  const io: ModelIo = { line: (s) => lines.push(s), error: (s) => errors.push(s) };
  return { client, io, calls, lines, errors };
}

describe("regent model local", () => {
  test("a server that is not running says where it looked and how to start it", () => {
    expect(statusLine(cpp)).toBe(
      "llama.cpp server isn't running at http://localhost:8080. Start it with `llama-server -m <model.gguf>`. Add it: regent model local llamacpp",
    );
  });

  test("with no kind it lists every server you run, added or not", async () => {
    const r = rig([
      [
        cpp,
        {
          ...cpp,
          kind: "ollama",
          label: "Ollama (local)",
          provider: "ollama",
          running: true,
          models: ["llama3.2"],
        },
      ],
    ]);
    expect(await localCommand(r.client, [], r.io)).toBe(0);
    expect(r.lines[0]).toBe("Servers you run (no key needed):");
    expect(
      r.lines.some((l) => l.includes("llama.cpp (local)") && l.includes("isn't running")),
    ).toBe(true);
    expect(r.lines.some((l) => l.includes("running · 1 model: llama3.2"))).toBe(true);
    expect(r.calls.map((c) => c.method)).toEqual(["providers.local"]);
  });

  test("picking llama.cpp adds it at its default URL and offers its models to set", async () => {
    const added = { ...cpp, provider: "llamacpp", running: true, models: ["qwen2.5-7b.gguf"] };
    const r = rig([[cpp], [added]]);
    expect(await localCommand(r.client, ["llama.cpp"], r.io)).toBe(0);
    expect(r.calls[1]).toEqual({
      method: "config.set",
      params: {
        path: "providers.llamacpp",
        value: { kind: "llamacpp", base_url: "http://localhost:8080" },
      },
    });
    expect(r.lines).toContain("  regent model set llamacpp/qwen2.5-7b.gguf");
  });

  test("an added server moves to a custom URL; a bad URL is refused before any write", async () => {
    const added = { ...cpp, provider: "llamacpp" };
    const r = rig([[added], [{ ...added, base_url: "http://box.lan:8080" }]]);
    expect(await localCommand(r.client, ["llamacpp", "http://box.lan:8080"], r.io)).toBe(0);
    expect(r.calls[1]?.params).toEqual({
      path: "providers.llamacpp.base_url",
      value: "http://box.lan:8080",
    });
    const bad = rig([[added]]);
    expect(await localCommand(bad.client, ["llamacpp", "box.lan:8080"], bad.io)).toBe(1);
    expect(bad.calls.map((c) => c.method)).toEqual(["providers.local"]);
  });

  test("an unknown kind names the ones there are", async () => {
    const r = rig([[cpp]]);
    expect(await localCommand(r.client, ["kobold"], r.io)).toBe(1);
    expect(r.errors[0]).toContain("llamacpp");
  });
});
