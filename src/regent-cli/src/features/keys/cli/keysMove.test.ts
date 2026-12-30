import { describe, expect, test } from "bun:test";
import type { IRpcClient, RpcFailure } from "@shared/kernel/contracts.ts";
import { err, ok, type Result } from "@shared/kernel/result.ts";
import { type KeysMoveIo, keysMoveCommand } from "./keysMove.ts";

const groq = {
  from: "REGENT_API_KEY",
  to: "GROQ_API_KEY",
  provider: "groq",
  reason: "groq has no key of its own. If REGENT_API_KEY holds your groq key, move it",
  rebind: true,
};
const speech = {
  from: "REGENT_SPEECH_API_KEY",
  to: "DEEPGRAM_API_KEY",
  provider: "deepgram speech",
  reason: "deepgram speech has no key of its own",
  rebind: false,
};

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
  const io: KeysMoveIo = { line: (s) => lines.push(s), error: (s) => errors.push(s) };
  const moves = () => calls.filter((c) => c.method === "keys.move").map((c) => c.params);
  return { client, io, calls, lines, errors, moves, text: () => lines.join("\n") };
}

const pending = { "keys.migrations": ok([groq, speech]) };

describe("regent keys move: arguments", () => {
  test("no args lists, and never moves", async () => {
    const r = rig(pending);
    expect(await keysMoveCommand(r.client, [], r.io)).toBe(0);
    expect(r.calls.map((c) => c.method)).toEqual(["keys.migrations"]);
  });

  test("two names move that pair, trimmed and upper-cased like `keys set`", async () => {
    const r = rig({ ...pending, "keys.move": ok({ moved: true, removed_from: true }) });
    expect(await keysMoveCommand(r.client, [" regent_api_key", "groq_api_key "], r.io)).toBe(0);
    expect(r.moves()).toEqual([{ from: "REGENT_API_KEY", to: "GROQ_API_KEY" }]);
  });

  test("one name, three names, or a flag is a usage error with no RPC at all", async () => {
    for (const args of [["REGENT_API_KEY"], ["A", "B", "C"], ["--yes"], ["A", "--force"]]) {
      const r = rig(pending);
      expect(await keysMoveCommand(r.client, args, r.io)).toBe(2);
      expect(r.calls).toEqual([]);
      expect(r.errors.join()).toContain("regent keys move <FROM> <TO>");
    }
  });
});

describe("regent keys move: output", () => {
  test("pending moves are numbered, with their reasons and the command to run", async () => {
    const r = rig(pending);
    await keysMoveCommand(r.client, [], r.io);
    const text = r.text();
    expect(text).toContain("1. REGENT_API_KEY → GROQ_API_KEY");
    expect(text).toContain("2. REGENT_SPEECH_API_KEY → DEEPGRAM_API_KEY");
    expect(text).toContain(groq.reason);
    expect(text).toContain(speech.reason);
    expect(text).toContain("regent keys move REGENT_API_KEY GROQ_API_KEY");
  });

  test("a rebind row says the move also points the provider at its own var", async () => {
    const r = rig(pending);
    await keysMoveCommand(r.client, [], r.io);
    const [first, second] = r.text().split("2. ");
    expect(first).toContain("points groq at GROQ_API_KEY");
    expect(second).not.toContain("points");
  });

  test("nothing pending says so and succeeds", async () => {
    const r = rig({ "keys.migrations": ok([]) });
    expect(await keysMoveCommand(r.client, [], r.io)).toBe(0);
    expect(r.text()).toContain("no pending key moves");
  });

  test("a deacon without keys.migrations is an error, not an empty list", async () => {
    const r = rig({ "keys.migrations": err({ kind: "rpc", message: "method not found" }) });
    expect(await keysMoveCommand(r.client, [], r.io)).toBe(1);
    expect(r.errors.join()).toContain("method not found");
  });

  test("a move that removed `from` says it was removed", async () => {
    const r = rig({ ...pending, "keys.move": ok({ moved: true, removed_from: true }) });
    await keysMoveCommand(r.client, ["REGENT_API_KEY", "GROQ_API_KEY"], r.io);
    const text = r.text();
    expect(text).toContain("REGENT_API_KEY → GROQ_API_KEY");
    expect(text).toContain("groq now reads GROQ_API_KEY");
    expect(text).toContain("REGENT_API_KEY removed");
  });

  test("a move that kept `from` says it was kept, and why it can be", async () => {
    const r = rig({ ...pending, "keys.move": ok({ moved: true, removed_from: false }) });
    await keysMoveCommand(r.client, ["REGENT_SPEECH_API_KEY", "DEEPGRAM_API_KEY"], r.io);
    const text = r.text();
    expect(text).toContain("REGENT_SPEECH_API_KEY kept");
    expect(text).not.toContain("now reads");
  });

  test("a pair that is not pending prints the deacon's error and exits 1", async () => {
    const refused = err({
      kind: "rpc" as const,
      message: "OPENAI_API_KEY -> GROQ_API_KEY is not a pending key move",
    });
    const r = rig({ ...pending, "keys.move": refused });
    expect(await keysMoveCommand(r.client, ["OPENAI_API_KEY", "GROQ_API_KEY"], r.io)).toBe(1);
    expect(r.errors.join()).toContain("is not a pending key move");
    expect(r.text()).not.toContain("removed");
  });

  test("the deacon's error is printed even when the pair is not in the list", async () => {
    const r = rig({
      "keys.migrations": ok([]),
      "keys.move": err({ kind: "rpc", message: "A -> B is not a pending key move" }),
    });
    expect(await keysMoveCommand(r.client, ["A", "B"], r.io)).toBe(1);
    expect(r.moves()).toEqual([{ from: "A", to: "B" }]);
    expect(r.errors.join()).toContain("A -> B is not a pending key move");
  });
});
