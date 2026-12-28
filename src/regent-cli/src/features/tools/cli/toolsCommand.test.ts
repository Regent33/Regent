// A mistyped tool name used to be written into the settings and called
// "disabled". Live, 2026-12-23.
import { expect, spyOn, test } from "bun:test";
import { EXIT } from "@app/cli/exit.ts";
import { exitCode, printError } from "@app/cli/runtime.ts";
import * as config from "@features/inspect/cli/deaconConfig.ts";
import type { IRpcClient } from "@shared/kernel/contracts.ts";
import { inShort, toolsSetCommand } from "./toolsCommand.ts";

const client = {
  call: async () => ({ ok: true, value: [{ name: "terminal" }] }),
} as unknown as IRpcClient;

/** Run it with `terminal` as the only tool; gives the code and what was saved. */
async function set(action: "enable" | "disable", name: string, force = false) {
  const quiet = [
    spyOn(process.stdout, "write").mockImplementation(() => true),
    spyOn(process.stderr, "write").mockImplementation(() => true),
  ];
  const read = spyOn(config, "readConfigKey").mockReturnValue(["old_tool"]);
  const saved = spyOn(config, "setConfigKeys").mockReturnValue({
    status: "ok",
    detail: "",
    json: null,
  });
  try {
    const code = await toolsSetCommand(client, "default", action, name, force);
    return { code, saved: saved.mock.calls.map((c) => c[1][0]?.[1]) };
  } finally {
    for (const spy of [...quiet, read, saved]) spy.mockRestore();
  }
}

test("only a tool that exists is turned off, unless forced", async () => {
  expect(await set("disable", "termnal")).toEqual({ code: 1, saved: [] });
  const list = (...names: string[]) => [names];
  expect(await set("disable", "terminal")).toEqual({
    code: 0,
    saved: list("old_tool", "terminal"),
  });
  expect(await set("disable", "mcp_x", true)).toEqual({
    code: 0,
    saved: list("old_tool", "mcp_x"),
  });
  // One that was turned off can always be turned on again.
  expect(await set("enable", "old_tool")).toEqual({ code: 0, saved: list() });
});

test("a tool is one line: its first sentence, never cut in a word", () => {
  const says = "Find files by `path` pattern (v1.2). `**` matches across directories.";
  expect(inShort(says, 80)).toBe("Find files by path pattern (v1.2).");
  expect(inShort(says, 24)).toBe("Find files by path…");
  expect(inShort("no full stop", 80)).toBe("no full stop");
});

test("wrong use ends with its own code, a failure keeps 1", () => {
  const stderr = spyOn(process.stderr, "write").mockImplementation(() => true);
  try {
    for (const said of [
      "usage: regent open <path>",
      "unknown option: --x",
      "unknown mom subcommand: y",
    ]) {
      printError(said);
      expect([said, exitCode(1), exitCode(0)]).toEqual([said, EXIT.usage, EXIT.ok]);
    }
    printError("unknown session s1");
    expect(exitCode(1)).toBe(EXIT.failure);
  } finally {
    stderr.mockRestore();
  }
});
