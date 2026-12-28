import { describe, expect, test } from "bun:test";
import type { IRpcClient, RpcFailure } from "@shared/kernel/contracts.ts";
import { err, ok, type Result } from "@shared/kernel/result.ts";
import { type GatekeeperIo, gatekeeperCommand } from "./gatekeeperCommand.ts";
import type { Decision } from "./gatekeeperEvidence.ts";

function rig(answers: Record<string, Result<unknown, RpcFailure>>) {
  const calls: { method: string; params: Record<string, unknown> }[] = [];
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
  const io: GatekeeperIo = {
    line: (s) => lines.push(s),
    error: (s) => errors.push(s),
    ask: async () => false,
  };
  const run = (...args: string[]) => gatekeeperCommand(client, args, io);
  return { calls, lines, errors, run };
}

const decision: Decision = {
  id: 7,
  ts: 1_792_320_000,
  kind: "turn_setup",
  mode: "shadow",
  version: "turn_setup@1",
  action: "prefetch:current_time",
  fallback: null,
  latency_ms: 240,
  cost_usd: 0.00002,
  answers: {
    needs_tools: { type: "noul", noul: 0.12 },
    prefetch: { type: "choice", choice: "current_time", confidence: 0.91 },
  },
  label: { verdict: "correct" },
  label_source: "auto:turn",
};

describe("regent gatekeeper: Phase 2's evidence", () => {
  test("calls on switches turn setup on for voice calls", async () => {
    const r = rig({
      "gatekeeper.set": ok({}),
      "gatekeeper.status": err({ kind: "rpc", message: "x" }),
    });
    await r.run("calls", "on");
    expect(r.calls[0]).toEqual({ method: "gatekeeper.set", params: { turn_setup_calls: true } });
    expect(await rig({}).run("calls", "maybe")).not.toBe(0);
  });

  test("ledger shows what Jev said and what Regent would do", async () => {
    const r = rig({ "gatekeeper.ledger": ok({ decisions: [decision] }) });
    expect(await r.run("ledger", "--last", "5")).toBe(0);
    expect(r.calls[0]?.params).toEqual({ limit: 5 });
    expect(r.lines[0]).toContain("#7");
    expect(r.lines[0]).toContain("would do prefetch:current_time");
    expect(r.lines[0]).toContain("correct (auto:turn)");
  });

  test("why lists every answer of the newest decision", async () => {
    const r = rig({ "gatekeeper.why": ok({ decision }) });
    expect(await r.run("why")).toBe(0);
    expect(r.lines.some((l) => l.includes("needs_tools") && l.includes("0.12"))).toBe(true);
    expect(r.lines.some((l) => l.includes("current_time (0.91)"))).toBe(true);
  });

  test("label takes only a decision number and correct or wrong", async () => {
    const r = rig({ "gatekeeper.label": ok({ labelled: true }) });
    expect(await r.run("label", "7", "wrong")).toBe(0);
    expect(r.calls[0]?.params).toEqual({ id: 7, verdict: "wrong" });
    expect(await r.run("label", "7", "maybe")).not.toBe(0);
    expect(await r.run("label", "x", "wrong")).not.toBe(0);
  });

  test("report reads plainly, and says how far from judging it is", async () => {
    const r = rig({
      "gatekeeper.report": ok({
        kind: "turn_setup",
        days: 7,
        decisions: 12,
        answered: 10,
        fallbacks: { timeout: 2 },
        latency_ms: { p50: 240, p95: 410 },
        would_do: { "prefetch:current_time": 3, none: 7 },
        labelled: 8,
        accuracy: { all: 0.75, needs_tools: 1, groups: 0.88, lookup: 0.75 },
        spent_usd: 0.0012,
        enough_to_judge: false,
      }),
    });
    expect(await r.run("report")).toBe(0);
    const text = r.lines.join("\n");
    expect(text).toContain("timeout 2");
    expect(text).toContain("75% overall");
    expect(text).toContain("8 of 100 labelled turns");
  });
});
