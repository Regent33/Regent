import { describe, expect, test } from "bun:test";
import { CLI_VERSION } from "@app/cli/help.ts";
import type { IRpcClient } from "@shared/kernel/contracts.ts";
import { ok } from "@shared/kernel/result.ts";
import { UpdateProblem } from "../domain/problem.ts";
import { showStatus, updateCommand } from "./updateCommand.ts";

// Derived from CLI_VERSION, never written out. The command decides "mixed
// installation" by comparing the deacon's version against the CLI's OWN, so a
// literal like "0.1.2" here stops meaning "matching install" the moment the
// CLI moves past it — at 0.1.3 three of these tests flipped to the opposite
// case and failed, having tested nothing of what their names claimed.
const NEWER_THAN_CLI = `${Number(CLI_VERSION.split(".")[0]) + 1}.0.0`;
const OLDER_THAN_CLI = "0.0.1"; // predates every release, and versions only go up

const client = (value: unknown): IRpcClient =>
  ({
    call: async () => ok(value),
    close: async () => undefined,
    onNotification: () => () => undefined,
  }) as IRpcClient;

const capture = () => {
  const lines: string[] = [];
  const errors: string[] = [];
  return {
    lines,
    errors,
    output: {
      line: (message: string) => lines.push(message),
      error: (message: string) => errors.push(message),
    },
  };
};

const advice = () => "Run it.";

describe("regent update", () => {
  test("reports a cached current release without mutating anything", async () => {
    expect(
      await showStatus(
        client({
          current: CLI_VERSION,
          latest: CLI_VERSION,
          available: false,
          checked_at: 1_786_900_000,
          source: "cache",
        }),
        capture().output,
        advice,
      ),
    ).toBe(0);
  });

  test("reports an available release", async () => {
    expect(
      await showStatus(
        client({
          current: CLI_VERSION,
          latest: NEWER_THAN_CLI,
          available: true,
          checked_at: 1_786_900_000,
          source: "network",
        }),
        capture().output,
        advice,
      ),
    ).toBe(0);
  });

  test("never checked and disabled are failures, not false up-to-date", async () => {
    expect(
      await showStatus(
        client({ current: CLI_VERSION, latest: null, available: false, source: "never" }),
        capture().output,
        advice,
        0,
      ),
    ).toBe(1);
    expect(
      await showStatus(
        client({ current: CLI_VERSION, latest: null, available: false, source: "disabled" }),
        capture().output,
        advice,
      ),
    ).toBe(1);
  });

  // On a new computer the engine is still asking GitHub when the terminal asks
  // the engine; that ended in "no cached release check yet".
  test("waits for the engine's first look", async () => {
    let asked = 0;
    const looking = { current: CLI_VERSION, latest: null, available: false, source: "never" };
    const found = { ...looking, latest: CLI_VERSION, source: "network" };
    const late: IRpcClient = {
      ...client(null),
      call: async () => ok(asked++ < 2 ? looking : found) as never,
    };
    const seen = capture();
    expect(await showStatus(late, seen.output, advice)).toBe(0);
    expect(seen.lines.join("\n")).toContain("up to date");
  });

  test("both mixed-install directions fail instead of claiming up to date", async () => {
    for (const status of [
      { current: NEWER_THAN_CLI, latest: NEWER_THAN_CLI, available: false, source: "cache" },
      { current: OLDER_THAN_CLI, latest: CLI_VERSION, available: true, source: "cache" },
      { current: "", latest: CLI_VERSION, available: false, source: "cache" },
    ]) {
      const seen = capture();
      expect(await showStatus(client(status), seen.output, advice)).toBe(1);
      expect(seen.lines.join("\n")).toContain("don't belong together");
      expect(seen.lines.join("\n")).not.toContain("up to date");
      expect(seen.errors.join("\n")).toContain("different versions");
    }
  });

  test("an available release comes with what to do on this installation", async () => {
    const seen = capture();
    const status = { current: CLI_VERSION, latest: NEWER_THAN_CLI, available: true };
    await showStatus(client({ ...status, source: "cache" }), seen.output, advice);
    expect(seen.lines.join("\n")).toContain("Run it.");
  });
});

describe("regent update options", () => {
  const run = async (args: string[], stop?: unknown) => {
    const seen = capture();
    const called: string[] = [];
    const act = (name: string) => async (options?: object) => {
      called.push(options ? `${name} ${JSON.stringify(options)}` : name);
      if (stop) throw stop;
      return true;
    };
    const status = async () => {
      called.push("status");
      return 0;
    };
    const actions = { status, apply: act("apply"), rollback: act("rollback") };
    const code = await updateCommand(args, actions, seen.output);
    return { code, called, errors: seen.errors.join("\n") };
  };

  test("each option does its own thing", async () => {
    for (const [args, does] of [
      [[], "status"],
      [["--check"], "status"],
      [["--apply"], 'apply {"yes":false}'],
      [["--apply", "--yes"], 'apply {"yes":true}'],
      [["--archive", "a b.zip"], 'apply {"yes":false,"archive":"a b.zip"}'],
      [["--rollback"], "rollback"],
    ] as const) {
      expect(await run([...args])).toEqual({ code: 0, called: [does], errors: "" });
    }
  });

  test("a wrong option does nothing at all", async () => {
    for (const args of [["--aply"], ["now"], ["--archive"], ["--apply", "--rollback"]]) {
      const { code, called, errors } = await run(args);
      expect([code, called]).toEqual([2, []]);
      expect(errors).toContain("usage: regent update");
    }
  });

  test("a stopped update names the step, what is still installed and what to do", async () => {
    const problem = new UpdateProblem("check the archive", "its SHA-256 is wrong", "Get it again.");
    const { code, errors } = await run(["--apply"], problem);
    expect(code).toBe(1);
    for (const part of ["check the archive", "SHA-256 is wrong", CLI_VERSION, "Get it again."]) {
      expect(errors).toContain(part);
    }
    const disk = await run(["--apply"], new Error("ENOSPC: no space left on device"));
    expect(disk.code).toBe(1);
    expect(disk.errors).toContain("no space left");
    expect(disk.errors).toContain("Nothing was changed");
  });
});
