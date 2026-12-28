import { describe, expect, test } from "bun:test";
import type { IRpcClient } from "@shared/kernel/contracts.ts";
import { err, ok } from "@shared/kernel/result.ts";
import { swarmCommand } from "./swarmCommand.ts";

function rig(config: unknown, refused?: string) {
  const sets: unknown[] = [];
  const lines: string[] = [];
  const errors: string[] = [];
  const client = {
    call: async (method: string, params: unknown) => {
      if (method === "config.get") return ok(config);
      sets.push(params);
      return refused ? err({ kind: "rpc", message: refused }) : ok({});
    },
  } as unknown as IRpcClient;
  const io = { line: (s: string) => lines.push(s), error: (s: string) => errors.push(s) };
  return { run: (...args: string[]) => swarmCommand(client, args, io), sets, lines, errors };
}

describe("regent swarm", () => {
  test("says what holds, also when nothing was ever set", async () => {
    const r = rig({});
    expect(await r.run()).toBe(0);
    expect(r.sets).toEqual([]);
    expect(r.lines[0]).toBe("Swarm: off, 3 agents at a time");
    expect(r.lines[2]).toContain("model effort ultra");
  });

  test("on, off and the number, alone or together", async () => {
    const r = rig({ swarm: { enabled: true, agents: 8 } });
    expect(await r.run("on", "8")).toBe(0);
    expect(await r.run("OFF")).toBe(0);
    expect(r.sets).toEqual([
      { path: "swarm.enabled", value: true },
      { path: "swarm.agents", value: 8 },
      { path: "swarm.enabled", value: false },
    ]);
    expect(r.lines[0]).toBe("Swarm: on, 8 agents at a time");
  });

  test("Ultra is told apart: it uses the agents either way", async () => {
    const ultra = rig({ swarm: { agents: 5 }, model: { effort: "ultra" } });
    await ultra.run("status");
    expect(ultra.lines[2]).toContain("up to 5 agents at a time");
    const resting = rig({ model: { effort: "ultra", thinking: false } });
    await resting.run("status");
    expect(resting.lines[2]).toContain("uses the same number");
  });

  test("anything else changes nothing", async () => {
    for (const words of [["many"], ["on", "off"], ["3", "4"], ["-2"], ["status", "3"]]) {
      const r = rig({});
      expect(await r.run(...words)).toBe(1);
      expect(r.sets).toEqual([]);
      expect(r.errors[0]).toContain("usage: regent swarm");
    }
    const r = rig({}, "rejected: swarm.agents: 40 must be a number from 2 to 20");
    expect(await r.run("40")).toBe(1);
    expect(r.errors[0]).toContain("2 to 20");
  });
});
