import { describe, expect, test } from "bun:test";
import type { Status } from "@features/gatekeeper/domain/status.ts";
import { err, ok } from "@shared/kernel/result.ts";
import { gatekeeperCommand } from "./gatekeeperCommand.ts";
import { rig, status } from "./gatekeeperRig.ts";

const base = { "gatekeeper.status": ok(status()), "gatekeeper.set": ok({ warnings: [] }) };

describe("regent gatekeeper", () => {
  test("status says what the mode does and how to switch calls", async () => {
    const see = async (over: Partial<Status>) => {
      const r = rig({ "gatekeeper.status": ok(status(over)) });
      await gatekeeperCommand(r.client, [], r.io);
      return r.lines.join("\n");
    };
    const off = await see({});
    expect(off).toContain("nothing is sent to Jev");
    expect(off).toContain("Butler and Regent anywhere: off");
    expect(off).toContain("regent gatekeeper calls on");
    const calls = { decisions: { turn_setup: { calls: true } } };
    expect(await see({ mode: "on", consent: true, ...calls })).toContain(
      "regent gatekeeper calls off",
    );
    // Calls switched on before the layer is: nothing happens yet, and it says so.
    expect(await see(calls)).toContain("on once the layer is");
  });

  test("bare command prints status", async () => {
    const r = rig(base);
    expect(await gatekeeperCommand(r.client, [], r.io)).toBe(0);
    expect(r.lines.join("\n")).toContain("typesafe/jev-1.13");
  });

  test("turning it on shows the notice and asks; a no changes nothing", async () => {
    const r = rig(base, false);
    expect(await gatekeeperCommand(r.client, ["shadow"], r.io)).toBe(1);
    expect(r.lines).toContain("NOTICE: what leaves your machine");
    expect(r.asked.length).toBe(1);
    expect(r.sets()).toEqual([]);
  });

  test("a yes records consent with the mode in one write", async () => {
    const r = rig(base, true);
    expect(await gatekeeperCommand(r.client, ["on"], r.io)).toBe(0);
    expect(r.sets()).toEqual([{ mode: "on", consent: true }]);
  });

  test("there is no flag that skips the consent question", async () => {
    const r = rig(base, false);
    expect(await gatekeeperCommand(r.client, ["shadow", "--yes"], r.io)).toBe(2);
    expect(r.sets()).toEqual([]);
  });

  test("with consent already given, only the mode changes", async () => {
    const r = rig({ ...base, "gatekeeper.status": ok(status({ consent: true })) });
    expect(await gatekeeperCommand(r.client, ["shadow"], r.io)).toBe(0);
    expect(r.asked).toEqual([]);
    expect(r.sets()).toEqual([{ mode: "shadow" }]);
  });

  test("off never asks", async () => {
    const r = rig(base);
    expect(await gatekeeperCommand(r.client, ["off"], r.io)).toBe(0);
    expect(r.asked).toEqual([]);
    expect(r.sets()).toEqual([{ mode: "off" }]);
  });

  test("settings edits map to gatekeeper.set params", async () => {
    const r = rig(base);
    await gatekeeperCommand(r.client, ["backend", "typesafe", "--standby", "none"], r.io);
    await gatekeeperCommand(r.client, ["model", "typesafe", "jev-1.13.0"], r.io);
    await gatekeeperCommand(r.client, ["base-url", "openrouter", "default"], r.io);
    await gatekeeperCommand(r.client, ["budget", "--daily", "1.5"], r.io);
    expect(r.sets()).toEqual([
      { primary: "typesafe", standby: "none" },
      { model: { backend: "typesafe", value: "jev-1.13.0" } },
      { base_url: { backend: "openrouter", value: "default" } },
      { daily_budget_usd: 1.5 },
    ]);
  });

  test("a refused write surfaces the deacon's reason and fails", async () => {
    const refused = err({ kind: "rpc" as const, message: "rejected — base_url must be https" });
    const r = rig({ ...base, "gatekeeper.set": refused });
    expect(await gatekeeperCommand(r.client, ["base-url", "openrouter", "http://x"], r.io)).toBe(1);
    expect(r.errors.join()).toContain("must be https");
  });

  test("test and bench render their results", async () => {
    const r = rig({
      "gatekeeper.test": ok({
        ok: true,
        backend: "typesafe",
        model_answered: "jev-1.13.0",
        latency_ms: 210,
        cost_usd: 0.00001,
      }),
      "gatekeeper.bench": ok({
        n: 3,
        backends: [
          {
            backend: "openrouter",
            calls: 3,
            ok: 2,
            failures: { timeout: 1 },
            p50_ms: 300,
            p95_ms: 420,
            cost_usd: 0.00003,
          },
        ],
      }),
    });
    expect(await gatekeeperCommand(r.client, ["test", "--backend", "typesafe"], r.io)).toBe(0);
    expect(await gatekeeperCommand(r.client, ["bench", "--n", "3"], r.io)).toBe(0);
    const text = r.lines.join("\n");
    expect(text).toContain("jev-1.13.0 in 210 ms");
    expect(text).toContain("2/3 ok");
    expect(text).toContain("1 timeout");
    expect(r.calls.map((c) => c.params)).toEqual([{ backend: "typesafe" }, { n: 3 }]);
  });

  test("a failed test exits non-zero with its reason", async () => {
    const r = rig({ "gatekeeper.test": ok({ ok: false, reason: "error", detail: "Auth" }) });
    expect(await gatekeeperCommand(r.client, ["test"], r.io)).toBe(1);
    expect(r.lines.join()).toContain("Auth");
  });

  test("no key says how to set one, not 'breaker'", async () => {
    const r = rig({ "gatekeeper.test": ok({ ok: false, reason: "no_key", detail: null }) });
    expect(await gatekeeperCommand(r.client, ["test"], r.io)).toBe(1);
    const text = r.lines.join();
    expect(text).toContain("regent keys set TYPESAFE_API_KEY --stdin");
    expect(text).not.toContain("breaker");
  });

  test("counts and a zero spend read naturally", async () => {
    const one = status({ today: { decisions: 1, fallbacks: 0, p50_ms: 200, p95_ms: 200 } });
    const r = rig({ "gatekeeper.status": ok(one) });
    await gatekeeperCommand(r.client, [], r.io);
    expect(r.lines.join(" ")).toContain("1 decision · 0 fallbacks · $0 of $0.50");
  });

  test("bad input is a usage error and calls nothing", async () => {
    for (const args of [
      ["bench", "--n", "0"],
      ["model", "typesafe"],
      ["budget"],
      ["wat"],
      ["status", "--nope"],
    ]) {
      const r = rig(base);
      expect(await gatekeeperCommand(r.client, args, r.io)).toBe(2);
      expect(r.calls).toEqual([]);
    }
  });

  test("a model on this computer says what it needs and asks for no consent", async () => {
    const route = { kind: "local", api_key_env: "", base_url: "", has_key: false, model: "" };
    const seen = async (over: Partial<Status["backends"][number]>) => {
      const r = rig({
        ...base,
        "gatekeeper.status": ok(status({ consent: false, backends: [{ ...route, ...over }] })),
      });
      expect(await gatekeeperCommand(r.client, ["on"], r.io)).toBe(0);
      expect(r.asked).toEqual([]);
      expect(r.sets()).toEqual([{ mode: "on" }]);
      return r.lines.join("\n");
    };
    expect(await seen({ running: false })).toContain("no model server answers");
    expect(await seen({ running: true, model_options: [] })).toContain("ollama pull");
    expect(await seen({ running: true, model_options: ["qwen3:1.7b"] })).toContain(
      "regent gatekeeper local qwen3:1.7b",
    );
    const ready = { running: true, model_options: ["m"], model: "m", has_key: true };
    const text = await seen(ready);
    expect(text).toContain("this computer · m · ready");
    expect(text).toContain("nothing leaves this computer");
  });
});
