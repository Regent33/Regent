import { expect, test } from "bun:test";
import { ownerHarness } from "@app/cli/ownerHarness.ts";
import { matchSlash } from "@app/config/commands.ts";
import { ok } from "@shared/kernel/result.ts";
import { mcpCommand } from "./mcpCommand.ts";

const server = {
  name: "docs",
  url: "https://example.com/mcp",
  revision: "original",
  enabled: true,
  status: "connected",
  tools: ["read"],
  allow_tools: ["read"],
  allow_chat: false,
  transport: "http",
};
const preset = {
  id: "learn",
  url: "https://learn.microsoft.com/api/mcp",
  label: "Microsoft Learn",
  category: "developer",
  status: "available",
  docs: "https://learn.microsoft.com",
};
const list = ok({ servers: [server], presets: [preset], vault: true, oauth: true });
const ack = ok({ name: "docs", ok: true });
test("chat menu includes MCP administration", () => {
  expect(matchSlash("/mcp")?.[0]?.name).toBe("mcp");
});
test("show a reviewed endpoint, search presets and add one without connecting", async () => {
  const r = ownerHarness({ "mcp.list": list, "mcp.add": ok({ ok: true, name: "learn" }) });
  for (const args of [
    ["show", "docs"],
    ["catalog", "developer"],
    ["add", "learn", "--preset", "learn"],
  ])
    expect(await mcpCommand("", args, r.io)).toBe(0);
  expect(r.lines.join("\n")).toContain(server.url);
  expect(r.calls.at(-1)).toEqual(["mcp.add", { name: "learn", url: preset.url }]);
});
test("show lists each tool, what it does and whether it is on", async () => {
  const tool_list = [
    { name: "find", about: "Looks for words." },
    { name: "read", about: "Reads a page.", paid: true },
  ];
  const one = { ...server, tools: ["find", "read"], tool_list };
  const said = async (docs: typeof server) => {
    const r = ownerHarness({ "mcp.list": ok({ servers: [docs], presets: [] }) });
    expect(await mcpCommand("", ["show", "docs"], r.io)).toBe(0);
    return r.lines.join("\n");
  };
  const some = await said(one);
  expect(some).toContain("off  find · Looks for words.");
  expect(some).toContain("on   read · costs money or credits, always asks · Reads a page.");
  expect(some).toContain("regent mcp set docs --allow-tool");
  expect(await said({ ...one, allow_tools: [] })).toContain("on   find");
  expect(await said(server)).toContain("on   read"); // an engine from before the list
});
test("edits use a revision, and cancelled edits never write", async () => {
  for (const yes of [false, true]) {
    const r = ownerHarness({ "mcp.list": list, "mcp.edit": ack }, yes);
    expect(await mcpCommand("", ["edit", "docs", "--url", "https://new.example/mcp"], r.io)).toBe(
      yes ? 0 : 1,
    );
    expect(r.calls.length).toBe(yes ? 2 : 1);
    if (yes)
      expect(r.calls[1]).toEqual([
        "mcp.edit",
        { name: "docs", revision: "original", url: "https://new.example/mcp" },
      ]);
  }
});
test("permissions, rename and delete are explicit actions", async () => {
  const r = ownerHarness(
    { "mcp.list": list, "mcp.set": ack, "mcp.edit": ack, "mcp.remove": ack },
    true,
  );
  for (const args of [
    ["set", "docs", "--chat", "on", "--allow-tool", "read"],
    ["rename", "docs", "notes"],
    ["delete", "docs"],
  ])
    expect(await mcpCommand("", args, r.io)).toBe(0);
  expect(r.calls).toContainEqual([
    "mcp.set",
    { name: "docs", revision: "original", allow_tools: ["read"], allow_chat: true },
  ]);
  expect(r.calls).toContainEqual([
    "mcp.edit",
    { name: "docs", revision: "original", new_name: "notes" },
  ]);
  expect(r.calls.at(-1)?.[0]).toBe("mcp.remove");
});
test("invalid edits and credentials supplied on argv are rejected before IPC", async () => {
  const r = ownerHarness({});
  for (const args of [
    ["edit", "docs", "--url", "https://x.example/?token=unsafe"],
    ["rename", "docs", "bad/name"],
    ["set", "docs", "--chat", "maybe"],
    ["credential", "docs", "--token", "danger"],
    ["set", "docs", "--allow-all", "--allow-tool", "read"],
  ])
    expect(await mcpCommand("", args, r.io)).toBe(2);
  expect(r.calls).toHaveLength(0);
  expect(r.errors.join(" ")).not.toContain("danger");
});
