import { expect, test } from "bun:test";
import { ownerHarness } from "@app/cli/ownerHarness.ts";
import { err, ok } from "@shared/kernel/result.ts";
import { mcpCommand } from "./mcpCommand.ts";

const local = {
  name: "local",
  revision: "local-revision",
  transport: "stdio",
  enabled: false,
  allow_chat: false,
  tools: [],
  allow_tools: [],
  status: "disabled",
  command: "/usr/bin/node",
  args: ["my server.js"],
};
const remote = {
  name: "work",
  revision: "work-revision",
  transport: "http",
  enabled: true,
  allow_chat: false,
  tools: ["read"],
  allow_tools: ["read"],
  status: "connected",
  url: "https://example.org/mcp",
};
const list = ok({
  servers: [local, remote],
  presets: [{ id: "notes", label: "Notes", status: "coming-later", docs: "https://example.org" }],
});

test("mcp list shows configured servers, tool counts, chat access and preset status", async () => {
  const r = ownerHarness({ "mcp.list": list });
  expect(await mcpCommand("", ["list"], r.io)).toBe(0);
  expect(r.calls).toEqual([["mcp.list", {}]]);
  const text = r.lines.join("\n");
  for (const fact of [
    "work",
    "http",
    "connected",
    "1 tool",
    "chat off",
    "local",
    "disabled",
    "stdio",
    "Notes",
    "coming-later",
  ]) {
    expect(text).toContain(fact);
  }
});

// He was told to allow one tool, and nothing said that twelve others were off
// (owner, 2026-12-29).
test("mcp list says which tools are switched off, and how to allow them", async () => {
  const server = { ...remote, tools: ["build", "read"], without_asking: true };
  const r = ownerHarness({ "mcp.list": ok({ servers: [server], presets: [] }) });
  await mcpCommand("", ["list"], r.io);
  const text = r.lines.join("\n");
  expect(text).toContain("Switched off: build");
  expect(text).toContain("regent mcp set work --allow-all");
  expect(text).toContain("Used without asking");
});

test("add saves one transport disabled, preserving argv and opt-in tool filters", async () => {
  const r = ownerHarness({ "mcp.add": ok({ ok: true, name: "notes" }) });
  expect(await mcpCommand("", ["add", "notes", "--url", "https://example.org/mcp"], r.io)).toBe(0);
  expect(await mcpCommand("", ["add", "notes", "--url", "http://127.0.0.1:8020/mcp"], r.io)).toBe(
    0,
  );
  expect(
    await mcpCommand(
      "",
      [
        "add",
        "notes",
        "--command",
        "/usr/bin/node",
        "--arg",
        "my server.js",
        "--arg=--stdio",
        "--allow-tool",
        "read",
        "--allow-tool",
        "search",
      ],
      r.io,
    ),
  ).toBe(0);
  expect(r.calls).toEqual([
    ["mcp.add", { name: "notes", url: "https://example.org/mcp" }],
    ["mcp.add", { name: "notes", url: "http://127.0.0.1:8020/mcp" }],
    [
      "mcp.add",
      {
        name: "notes",
        command: "/usr/bin/node",
        args: ["my server.js", "--stdio"],
        allow_tools: ["read", "search"],
      },
    ],
  ]);
  expect(r.lines.join("\n")).toContain("regent mcp connect notes");
});

test("add rejects unsafe, malformed and ambiguous arguments without printing them", async () => {
  const r = ownerHarness({}, true);
  for (const flags of [
    [],
    ["--command", "node"],
    ["--command", "/usr/bin/node", "--url", "https://example.org"],
    ["--url", "http://example.org"],
    ["--url", "https://example.org?access_token=fixture-value"],
    ["--url", "https://alice:fixture-value@example.org/mcp"],
    ["--url", "https://example.org#fixture-value"],
    ["--url", "https://example.org", "--arg", "x"],
    ["--url", "https://example.org", "--url", "https://other.example.org"],
    ["--command", "/usr/bin/node", "--arg=--token=fixture-value"],
    ["--command", "/usr/bin/node", "--arg=--api-key", "--arg", "fixture-value"],
    ["--command", "/usr/bin/node", "--arg", "unsafe\x1b"],
    ["--url", "https://example.org", "--token", "fixture-value"],
    ["--url", "https://example.org", "--allow-chat"],
    ["--url"],
  ])
    expect(await mcpCommand("", ["add", "notes", ...flags], r.io)).toBe(2);
  expect(r.calls).toEqual([]);
  expect(r.lines).toEqual([]);
  expect(r.errors.join("\n")).not.toContain("fixture-value");
});

test("connect previews the local executable and its arguments and needs explicit consent", async () => {
  const replies = {
    "mcp.list": list,
    "mcp.connect": ok({
      ok: true,
      name: "local",
      tools: ["read"],
      notes: ['"make.cube" was left out'],
    }),
  };
  const no = ownerHarness(replies);
  expect(await mcpCommand("", ["connect", "local"], no.io)).toBe(1);
  expect(no.prompts[0]).toContain("/usr/bin/node");
  expect(no.prompts[0]).toContain("my server.js");
  expect(no.calls).toEqual([["mcp.list", {}]]);
  const yes = ownerHarness(replies, true);
  expect(await mcpCommand("", ["connect", "local"], yes.io)).toBe(0);
  expect(yes.calls).toEqual([
    ["mcp.list", {}],
    ["mcp.connect", { name: "local", revision: "local-revision" }],
  ]);
  const said = yes.lines.join("\n");
  for (const text of ["1 tool", '"make.cube" was left out', "regent mcp show local"])
    expect(said).toContain(text);
});

test("remote connect, disconnect, and confirmed removal target only the requested server", async () => {
  const r = ownerHarness(
    {
      "mcp.list": list,
      "mcp.connect": ok({ ok: true, name: "work", tools: [] }),
      "mcp.disconnect": ok({ ok: true, name: "work" }),
      "mcp.remove": ok({ ok: true, name: "work" }),
    },
    true,
  );
  for (const verb of ["connect", "disconnect", "remove"]) {
    expect(await mcpCommand("", [verb, "work"], r.io)).toBe(0);
  }
  expect(r.calls).toEqual([
    ["mcp.list", {}],
    ["mcp.connect", { name: "work", revision: "work-revision" }],
    ["mcp.list", {}],
    ["mcp.disconnect", { name: "work" }],
    ["mcp.list", {}],
    ["mcp.remove", { name: "work" }],
  ]);
  expect(r.prompts.length).toBe(1);
  expect(r.prompts[0]).toContain("Remove");
});

test("missing servers, engine errors, and declined removal never report success", async () => {
  const r = ownerHarness({
    "mcp.list": list,
    "mcp.disconnect": err({ kind: "rpc", message: "write refused" }),
  });
  expect(await mcpCommand("", ["connect", "unknown"], r.io)).toBe(1);
  expect(await mcpCommand("", ["remove", "work"], r.io)).toBe(1);
  expect(await mcpCommand("", ["disconnect", "work"], r.io)).toBe(1);
  expect(r.calls).toEqual([
    ["mcp.list", {}],
    ["mcp.list", {}],
    ["mcp.list", {}],
    ["mcp.disconnect", { name: "work" }],
  ]);
  expect(r.errors.join("\n")).toContain("write refused");
  expect(r.lines).toEqual([]);
});

test("unexpected verbs, flags, and names cannot reach the engine", async () => {
  const r = ownerHarness({}, true);
  for (const args of [
    ["serve", "--extra"],
    ["list", "extra"],
    ["connect"],
    ["connect", "bad__name"],
    ["connect", "work", "--yes"],
    ["remove", "Bad"],
    ["off", "work"],
  ])
    expect(await mcpCommand("", args, r.io)).toBe(2);
  expect(r.calls).toEqual([]);
});

test("the catalog says which services spend credits", async () => {
  const preset = (id: string, more = {}) => ({ id, label: id, category: "media", ...more });
  const presets = [preset("kling", { spends: true }), preset("hugging-face")];
  const r = ownerHarness({ "mcp.list": ok({ servers: [], presets }) });
  expect(await mcpCommand("", ["catalog", "media"], r.io)).toBe(0);
  expect(r.lines).toEqual([
    "kling · kling · media · Uses your credits there. Regent asks first.",
    "hugging-face · hugging-face · media",
  ]);
});
