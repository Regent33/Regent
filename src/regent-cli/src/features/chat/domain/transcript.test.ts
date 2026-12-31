import { expect, test } from "bun:test";
import { type ChatState, initialChatState, reduceChat } from "./transcript.ts";

// Fold a sequence of actions, like the viewmodel does for live events.
function run(actions: Parameters<typeof reduceChat>[1][]): ChatState {
  return actions.reduce(reduceChat, initialChatState);
}

const event = (method: string, params: Record<string, unknown> = {}) =>
  ({ type: "deaconEvent", method, params }) as const;

test("a streamed turn commits the buffer and returns to idle", () => {
  const s = run([
    { type: "userMessage", text: "hi" },
    event("turn.started"),
    event("message.delta", { text: "Hel" }),
    event("message.delta", { text: "lo" }),
    event("turn.complete"),
  ]);
  expect(s.phase).toBe("idle");
  expect(s.streaming).toBe("");
  expect(s.entries.map((e) => e.kind)).toEqual(["user", "assistant"]);
  const assistant = s.entries[1];
  expect(assistant?.kind === "assistant" && assistant.text).toBe("Hello");
});

test("tool.start commits in-flight stream then logs an activity line", () => {
  const s = run([
    event("message.delta", { text: "thinking" }),
    event("tool.start", { tool: "web_search" }),
  ]);
  // streamed text committed as assistant; the step is at work below it
  expect(s.entries.map((e) => e.kind)).toEqual(["assistant"]);
  expect(s.running.map((step) => step.tool)).toEqual(["Web search"]);
  expect(s.streamingActive).toBe(false);
});

test("a step that starts agents says how many", () => {
  const label = (agents: number) => {
    return run([event("tool.start", { tool: "delegate_task", agents })]).running[0]?.tool;
  };
  expect(label(3)).toBe("Agents · 3 agents");
  expect(label(1)).toBe("Agents · 1 agent");
});

test("a step goes into the chat as it ends: how it went, and how long it took", () => {
  const at = (now: number, method: string, params: Record<string, unknown>) =>
    ({ type: "deaconEvent", method, params, now }) as const;
  const s = run([
    at(1000, "tool.start", { tool: "read_file", args_summary: '{"path":"a.ts"}' }),
    at(1200, "tool.start", { tool: "terminal", args_summary: '{"command":"bun test"}' }),
    at(1500, "tool.complete", { tool: "terminal", is_error: true }),
    at(3000, "tool.complete", { tool: "read_file", is_error: false }),
    at(3100, "tool.complete", { tool: "never_began", is_error: true }),
  ]);
  expect(s.running).toEqual([]);
  expect(s.entries).toMatchObject([
    { kind: "tool", tool: "Run a command", on: "bun test", ms: 300, end: "failed" },
    { kind: "tool", tool: "Read a file", on: "a.ts", ms: 2000 },
  ]);
  expect(s.entries[1]).not.toHaveProperty("end");
});

test("a step you said no to leaves no line of its own; one the stop cut off says so", () => {
  const start = event("tool.start", { tool: "terminal" });
  const no = run([
    start,
    event("approval.request", { tool: "terminal", action: "rm x" }),
    { type: "approvalResolved", approved: false },
    event("tool.complete", { tool: "terminal", is_error: true }),
  ]);
  expect(no.entries.map((e) => e.kind)).toEqual(["approvalAsk", "approvalResolved"]);
  const cut = run([start, event("turn.interrupted", {})]);
  expect(cut.entries).toMatchObject([{ kind: "tool", end: "cut" }, { text: "interrupted" }]);
  expect(cut.running).toEqual([]);
});

test("approval.request enters approving and resolving returns to busy", () => {
  const asked = run([event("approval.request", { tool: "shell", action: "rm -rf /tmp/x" })]);
  expect(asked.phase).toBe("approving");
  expect(asked.approval).toMatchObject({ tool: "shell", action: "rm -rf /tmp/x", card: "" });
  expect(asked.entries.map((e) => e.kind)).toEqual(["approvalAsk"]);
  expect(asked.entries[0]).not.toHaveProperty("why");
  const why = "It runs on this computer.\u001b[2J";
  const told = run([event("approval.request", { tool: "regent", action: "Connect", reason: why })]);
  // A page's name may stand in it, and a page may move the cursor.
  expect(told.entries[0]).toMatchObject({ why: "It runs on this computer.\ufffd[2J" });

  const resolved = reduceChat(asked, { type: "approvalResolved", approved: true });
  expect(resolved.phase).toBe("busy");
  expect(resolved.approval).toBeNull();
  expect(resolved.entries.at(-1)?.kind).toBe("approvalResolved");
});

test("message.complete appends a non-streamed reply", () => {
  const s = run([event("message.complete", { reply: "done" })]);
  expect(s.entries.map((e) => e.kind)).toEqual(["assistant"]);
  const a = s.entries[0];
  expect(a?.kind === "assistant" && a.text).toBe("done");
});

test("message.complete commits the authoritative reply once (stream is preview)", () => {
  const s = run([
    { type: "userMessage", text: "hi" },
    event("message.delta", { text: "Hel" }),
    event("message.delta", { text: "lo" }),
    event("message.complete", { reply: "Hello" }),
  ]);
  const assistants = s.entries.filter((e) => e.kind === "assistant");
  expect(assistants).toHaveLength(1);
  const a = assistants[0];
  expect(a?.kind === "assistant" && a.text).toBe("Hello");
  expect(s.streaming).toBe("");
});

test("message.complete collapses a mid-turn partial into the final reply (no duplicate)", () => {
  const s = run([
    { type: "userMessage", text: "search X" },
    event("message.delta", { text: "Here's the answer with refs" }),
    // the model committed the streamed answer by calling a tool mid-turn…
    event("tool.start", { tool: "update_persona" }),
    event("tool.complete", { tool: "update_persona", is_error: false }),
    // …then the authoritative reply extends it with a closing line
    event("message.complete", { reply: "Here's the answer with refs\n\nWant more?" }),
  ]);
  const assistants = s.entries.filter((e) => e.kind === "assistant");
  expect(assistants).toHaveLength(1);
  const a = assistants[0];
  expect(a?.kind === "assistant" && a.text).toBe("Here's the answer with refs\n\nWant more?");
});

test("message.complete collapses a REVISED mid-turn answer (shared prefix, not exact)", () => {
  // The model streamed an answer, committed it via a tool call, then re-streamed
  // a reworded version (a word changed mid-text, so it's NOT an exact prefix).
  const partial = "Here's what came up:\n\n- Doggie is a streamer\n- Chanel is a dog";
  const final = "Here's what came up:\n\n- Doggie is a Twitch streamer\n- Chanel is a dog\n- More";
  const s = run([
    { type: "userMessage", text: "search doggy" },
    event("message.delta", { text: partial }),
    event("tool.start", { tool: "web_search" }), // commits the streamed partial
    event("tool.complete", { tool: "web_search", is_error: false }),
    event("message.complete", { reply: final }),
  ]);
  const assistants = s.entries.filter((e) => e.kind === "assistant");
  expect(assistants).toHaveLength(1);
  expect(assistants[0]?.kind === "assistant" && assistants[0].text).toBe(final);
});

test("message.complete does not touch a previous turn's answer that shares a prefix", () => {
  const s = run([
    { type: "userMessage", text: "q1" },
    event("message.complete", { reply: "Hello" }),
    { type: "userMessage", text: "q2" },
    event("message.complete", { reply: "Hello there, more" }),
  ]);
  const assistants = s.entries.filter((e) => e.kind === "assistant");
  expect(assistants).toHaveLength(2);
});

test("mid-turn assistant text is non-final; the completed reply is final", () => {
  const s = run([
    { type: "userMessage", text: "search" },
    event("message.delta", { text: "Hold on, I'm on it" }),
    event("tool.start", { tool: "web_search" }), // commits the preamble mid-turn
    event("tool.complete", { tool: "web_search", is_error: false }),
    event("message.complete", { reply: "Here are the results." }),
  ]);
  const assistants = s.entries.filter((e) => e.kind === "assistant");
  const preamble = assistants.find((e) => e.kind === "assistant" && e.text.includes("Hold on"));
  const reply = assistants.find((e) => e.kind === "assistant" && e.text.includes("results"));
  expect(preamble?.kind === "assistant" && preamble.final).toBe(false);
  expect(reply?.kind === "assistant" && reply.final).toBe(true);
});

test("turn.usage updates the context meter and model", () => {
  const s = run([
    event("turn.usage", {
      context_tokens: 16100,
      max_context_tokens: 524300,
      model: "minimax-m3",
    }),
  ]);
  expect(s.contextTokens).toBe(16100);
  expect(s.maxContextTokens).toBe(524300);
  expect(s.model).toBe("minimax-m3");
});

test("turn.interrupted commits the stream, notes it, and clears busy", () => {
  const s = run([event("message.delta", { text: "partial" }), event("turn.interrupted")]);
  expect(s.phase).toBe("idle");
  expect(s.entries.map((e) => e.kind)).toEqual(["assistant", "note"]);
});

test("entry ids are unique and monotonic (stable keys for <Static>)", () => {
  const s = run([
    { type: "userMessage", text: "a" },
    event("tool.start", { tool: "t" }),
    event("message.complete", { reply: "b" }),
  ]);
  const ids = s.entries.map((e) => e.id);
  expect(new Set(ids).size).toBe(ids.length);
  expect(ids).toEqual([...ids].sort((x, y) => x - y));
});

// A finished background job. The CLI had no case for this at all, so a `regent`
// user got no proactive report and had to run `regent jobs` on a hunch.
test("job.finished renders a note and marks a non-finished state as a warning", () => {
  const ok = run([event("job.finished", { label: "build the tracker", state: "finished" })]);
  expect(ok.entries.map((e) => e.kind)).toEqual(["note"]);
  const note = ok.entries[0] as { kind: "note"; text: string };
  expect(note.text).toContain("build the tracker");
  expect(note.text).toContain("finished");
  expect(note.text.startsWith("✅")).toBe(true);

  // Relaying a timed-out job as done is the laundering the job note forbids.
  const bad = run([event("job.finished", { label: "serve the 3d build", state: "timed_out" })]);
  const warn = bad.entries[0] as { kind: "note"; text: string };
  expect(warn.text.startsWith("⚠️")).toBe(true);
  expect(warn.text).toContain("timed_out");
});

test("job.finished without a label is ignored rather than rendering an empty note", () => {
  expect(run([event("job.finished", { state: "finished" })]).entries).toEqual([]);
});

test("job.finished commits streamed text first so ordering is preserved", () => {
  const s = run([
    event("message.delta", { text: "mid-turn" }),
    event("job.finished", { label: "a job", state: "finished" }),
  ]);
  expect(s.entries.map((e) => e.kind)).toEqual(["assistant", "note"]);
});

// ── structured questions ────────────────────────────────────────────────────

test("what Regent remembered is shown, once it is saved", () => {
  const start = {
    tool: "memory",
    args_summary: '{"action":"add","content":"Sam takes the 7:40 train","target":"user"}',
  };
  const after = (result_summary: string) => {
    const begun = reduceChat(initialChatState, {
      type: "deaconEvent",
      method: "tool.start",
      params: start,
    });
    const done = { tool: "memory", is_error: false, result_summary };
    return reduceChat(begun, {
      type: "deaconEvent",
      method: "tool.complete",
      params: done,
    }).entries.at(-1);
  };
  expect(after('{"result":"saved","success":true}')).toMatchObject({
    kind: "note",
    text: "✓ remembered: Sam takes the 7:40 train",
  });
  // One that waits for a yes isn't remembered yet.
  expect(after('{"success":true,"saved":false}')).toMatchObject({ kind: "tool" });
});
