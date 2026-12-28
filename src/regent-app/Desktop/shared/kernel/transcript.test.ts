// Domain tests — zero I/O (Section 7): happy streaming path, non-streaming
// reply path, and the failure paths (turn error + submit failure).
import { describe, expect, test } from "bun:test";
import { type TranscriptState, emptyTranscript, reduceTranscript } from "./transcript";

const run = (events: Parameters<typeof reduceTranscript>[1][]): TranscriptState =>
  events.reduce(reduceTranscript, emptyTranscript);

describe("reduceTranscript", () => {
  test("streams deltas into one assistant item and seals on turn end", () => {
    const s = run([
      { type: "submitted", text: "hi" },
      { type: "delta", text: "Hel" },
      { type: "delta", text: "lo" },
      { type: "ended" },
    ]);
    expect(s.items).toEqual([
      { kind: "user", text: "hi" },
      { kind: "assistant", text: "Hello", streaming: false },
    ]);
    expect(s.busy).toBe(false);
  });

  test("each round of a goal keeps its own reply", () => {
    const s = run([
      { type: "submitted", text: "/goal tests pass" },
      { type: "delta", text: "try 1" },
      { type: "reply", text: "try 1" },
      { type: "notice", text: "not there yet", tone: "ok", round: true },
      { type: "delta", text: "try" },
      { type: "reply", text: "try 2" },
      { type: "notice", text: "goal met", tone: "ok", round: true },
      { type: "ended" },
    ]);
    const said = s.items.flatMap((i) => (i.kind === "assistant" ? [i.text] : []));
    expect(said).toEqual(["try 1", "try 2"]);
  });

  test("non-streaming reply replaces the partial and busy tracks the turn", () => {
    const mid = run([{ type: "submitted", text: "q" }, { type: "delta", text: "par" }]);
    expect(mid.busy).toBe(true);
    const s = [{ type: "reply", text: "full answer" } as const, { type: "ended" } as const].reduce(
      reduceTranscript,
      mid,
    );
    expect(s.items.at(-1)).toEqual({ kind: "assistant", text: "full answer", streaming: false });
    expect(s.items.filter((i) => i.kind === "assistant")).toHaveLength(1);
  });

  test("what a turn made stands under its last answer, never under an older one", () => {
    const made = [{ name: "deck.pptx", rel: "sales/deck.pptx", bytes: 4, kind: "other" } as const];
    const s = run([
      { type: "submitted", text: "a deck" },
      { type: "delta", text: "On it." },
      { type: "tool-start", name: "terminal" },
      { type: "delta", text: "Done." },
      { type: "ended", made },
    ]);
    expect(s.items.filter((i) => i.kind === "assistant").map((i) => i.made)).toEqual([undefined, made]);
    const silent = [{ type: "submitted", text: "again" } as const, { type: "ended", made } as const].reduce(reduceTranscript, run([{ type: "delta", text: "old" }]));
    expect(silent.items.some((i) => i.kind === "assistant" && i.made !== undefined)).toBe(false);
  });

  test("turn error surfaces verbatim after the sealed partial", () => {
    const s = run([
      { type: "submitted", text: "q" },
      { type: "delta", text: "part" },
      { type: "ended", error: "402 insufficient credit" },
    ]);
    expect(s.items.at(-1)).toEqual({ kind: "error", message: "402 insufficient credit" });
    expect(s.items.at(-2)).toEqual({ kind: "assistant", text: "part", streaming: false });
    expect(s.busy).toBe(false);
  });

  // Stopping or barging in used to end the turn with the backend's "core:
  // interrupted" in a red error bubble — a failure notice for something the
  // person had just chosen to do.
  test("a deliberate interruption ends with a quiet notice, not an error", () => {
    const s = run([
      { type: "submitted", text: "q" },
      { type: "delta", text: "half an answ" },
      { type: "ended", notice: "Took note — picking up your new message." },
    ]);
    expect(s.items.at(-1)).toEqual({
      kind: "notice",
      text: "Took note — picking up your new message.",
      tone: "ok",
    });
    // The partial reply is still sealed and kept.
    expect(s.items.at(-2)).toEqual({ kind: "assistant", text: "half an answ", streaming: false });
    expect(s.busy).toBe(false);
  });

  test("a real error still wins over a notice", () => {
    const s = run([
      { type: "submitted", text: "q" },
      { type: "ended", error: "402 insufficient credit", notice: "ignored" },
    ]);
    expect(s.items.at(-1)).toEqual({ kind: "error", message: "402 insufficient credit" });
  });

  test("seed fills an empty transcript but never clobbers live turns", () => {
    const seeded = run([
      { type: "seeded", items: [{ kind: "user", text: "old q" }] },
    ]);
    expect(seeded.items).toEqual([{ kind: "user", text: "old q" }]);
    const live = run([
      { type: "submitted", text: "new q" },
      { type: "seeded", items: [{ kind: "user", text: "old q" }] },
    ]);
    expect(live.items).toEqual([{ kind: "user", text: "new q" }]);
  });

  test("tool rows interleave per step and reply consolidates the turn's text", () => {
    const s = run([
      { type: "submitted", text: "do it" },
      { type: "delta", text: "Let me look. " },
      { type: "tool-start", name: "computer_use" },
      { type: "tool-end", name: "computer_use" },
      { type: "delta", text: "Found it." },
      { type: "reply", text: "Let me look. Found it." },
      { type: "ended" },
    ]);
    expect(s.items).toEqual([
      { kind: "user", text: "do it" },
      { kind: "tool", name: "computer_use", done: true, isError: undefined },
      { kind: "assistant", text: "Let me look. Found it.", streaming: false },
    ]);
  });

  test("assistant text before a tool stops streaming (no lingering loader)", () => {
    // The field bug: text → tool → text left EVERY earlier text block with
    // streaming:true, so each kept showing its ••• loader mid-turn.
    const s = run([
      { type: "submitted", text: "research it" },
      { type: "delta", text: "I'll search first." },
      { type: "tool-start", name: "web_search" },
      { type: "tool-end", name: "web_search" },
      { type: "delta", text: "Now digging deeper." },
      { type: "tool-start", name: "web_fetch" },
    ]);
    const streaming = s.items.filter((i) => i.kind === "assistant" && i.streaming);
    expect(streaming).toEqual([]); // no assistant block is left spinning
    expect(s.items.filter((i) => i.kind === "assistant")).toEqual([
      { kind: "assistant", text: "I'll search first.", streaming: false },
      { kind: "assistant", text: "Now digging deeper.", streaming: false },
    ]);
  });

  test("edit-tool code disclosure survives start and completion", () => {
    const code = {
      kind: "replace" as const,
      path: "src/main.rs",
      before: "old()",
      after: "new()",
    };
    const s = run([
      { type: "submitted", text: "fix it" },
      { type: "tool-start", name: "file_edit", detail: code.path, code },
      { type: "tool-end", name: "file_edit", adds: 1, dels: 1 },
    ]);
    expect(s.items[1]).toMatchObject({
      kind: "tool",
      name: "file_edit",
      done: true,
      detail: "src/main.rs",
      code,
    });
  });

  test("approval flow: request renders, resolution marks it, turn continues", () => {
    const s = run([
      { type: "submitted", text: "close the tab" },
      { type: "approval", tool: "computer_use", action: "click (240,67)", reason: "browser action" },
      { type: "approval-resolved", approved: true },
      { type: "reply", text: "Done." },
      { type: "ended" },
    ]);
    expect(s.items[1]).toEqual({
      kind: "approval",
      tool: "computer_use",
      action: "click (240,67)",
      reason: "browser action",
      resolved: "approved",
    });
    expect(s.items.at(-1)).toEqual({ kind: "assistant", text: "Done.", streaming: false });
  });

  test("submit failure lands as an error item and clears busy", () => {
    const s = run([
      { type: "submitted", text: "q" },
      { type: "failed", message: "deacon is not running" },
    ]);
    expect(s.items.at(-1)).toEqual({ kind: "error", message: "deacon is not running" });
    expect(s.busy).toBe(false);
  });

  // Attachments are only on disk once staged; until then nothing may ask the
  // deacon for them, so the echo carries `staging` and `staged` ends it.
  test("an echo with attachments is staging until staged swaps in the paths", () => {
    const echoed = run([{ type: "submitted", text: "look", attachments: ["a.png", "b.svg"] }]);
    expect(echoed.items[0]).toMatchObject({ kind: "user", attachments: ["a.png", "b.svg"], staging: true });
    const staged = reduceTranscript(echoed, {
      type: "staged",
      names: ["a.png", "b.svg"],
      paths: ["/h/attachments/s1/a.png", "/h/attachments/s1/b.svg"],
    });
    expect(staged.items[0]).toEqual({
      kind: "user",
      text: "look",
      attachments: ["/h/attachments/s1/a.png", "/h/attachments/s1/b.svg"],
    });
  });

  test("staged without paths (upload failed) ends staging and keeps the names", () => {
    const s = run([
      { type: "submitted", text: "", attachments: ["a.png"] },
      { type: "staged", names: ["a.png"] },
    ]);
    expect(s.items[0]).toEqual({ kind: "user", text: "", attachments: ["a.png"] });
  });

  // `failed` names no message, so it must not guess one: whoever fails dispatches
  // `staged {names}` for its own message (useChatSubmit). A text-only barge that
  // fails must not release an earlier picture that is still uploading.
  test("a failure does not end the staging of a message it knows nothing about", () => {
    const s = run([
      { type: "submitted", text: "look", attachments: ["scan.tiff"] },
      { type: "submitted", text: "and?" },
      { type: "failed", message: "the agent backend exited" },
    ]);
    expect(s.items[0]).toMatchObject({ attachments: ["scan.tiff"], staging: true });
    expect(s.items.at(-1)).toMatchObject({ kind: "error" });
    // The picture's own upload settling still finds its message.
    const settled = reduceTranscript(s, { type: "staged", names: ["scan.tiff"] });
    expect(settled.items[0]).toEqual({ kind: "user", text: "look", attachments: ["scan.tiff"] });
  });

  test("staged only touches the message that carried those names", () => {
    const s = run([
      { type: "submitted", text: "one", attachments: ["a.png"] },
      { type: "submitted", text: "two", attachments: ["b.png"] },
      { type: "staged", names: ["a.png"], paths: ["/h/attachments/s1/a.png"] },
    ]);
    expect(s.items[0]).toEqual({ kind: "user", text: "one", attachments: ["/h/attachments/s1/a.png"] });
    expect(s.items[1]).toMatchObject({ attachments: ["b.png"], staging: true });
  });

  test("a text-only echo is never staging", () => {
    expect(run([{ type: "submitted", text: "hi" }]).items[0]).toEqual({
      kind: "user",
      text: "hi",
      attachments: undefined,
      context: undefined,
    });
  });
});

test("a question that nobody answered in time can't be answered any more", () => {
  const ask = (tool: string) => ({ type: "approval", tool, action: "x", reason: "" }) as const;
  const lapsed = (state: TranscriptState) => state.items.map((i) => (i.kind === "approval" ? i.resolved : undefined)).filter((r) => r !== undefined);
  const waiting = run([{ type: "submitted", text: "go" }, ask("terminal")]);
  expect(lapsed(reduceTranscript(waiting, { type: "tool-end", name: "web_search" }))).toEqual([]);
  expect(lapsed(reduceTranscript(waiting, { type: "tool-end", name: "terminal" }))).toEqual(["lapsed"]);
  expect(lapsed(reduceTranscript(waiting, { type: "ended" }))).toEqual(["lapsed"]);
  const yes = reduceTranscript(waiting, { type: "approval-resolved", approved: true });
  expect(lapsed(reduceTranscript(yes, { type: "tool-end", name: "terminal" }))).toEqual(["approved"]);
});
