import { expect, test } from "bun:test";
import { ownerHarness } from "@app/cli/ownerHarness.ts";
import { err, ok } from "@shared/kernel/result.ts";
import { sandboxCommand } from "./sandboxCommand.ts";

const status = {
  enabled: true,
  vm: true,
  local: { tier: "native", why: "Local fallback" },
  chat_platform: { tier: null, why: "A VM is required" },
  native: { ready: true, hint: null },
  vm_tier: { ready: false, why: "Image missing" },
  limits: "Native tier limits",
  network_ceiling: "Proxy only",
  labels: true,
  allow_domains: ["example.org"],
  blocked: [{ at_ms: 1000, host: "blocked.example", port: 443 }],
};

test("sandbox status distinguishes requested and available tiers, refusals, and network limits", async () => {
  const r = ownerHarness({ "sandbox.status": ok(status) });
  expect(await sandboxCommand("", ["status", "--details"], r.io)).toBe(0);
  expect(r.calls).toEqual([["sandbox.status", {}]]);
  const text = r.lines.join("\n");
  for (const fact of [
    "Local commands: native",
    "Chat-platform commands: refused",
    "A VM is required",
    "Native: ready",
    "VM: unavailable",
    "Image missing",
    "Native tier limits",
    "Proxy only",
    "example.org",
    "Windows labels: present",
    "blocked.example:443",
  ])
    expect(text).toContain(fact);
});

test("allow and unlabel need a person, deny only removes an exact allowlist rule", async () => {
  const r = ownerHarness({ "sandbox.deny": ok(status) });
  expect(await sandboxCommand("", ["allow", ".example.org"], r.io)).toBe(1);
  expect(await sandboxCommand("", ["unlabel"], r.io)).toBe(1);
  expect(r.prompts[0]).toContain("subdomains");
  expect(r.prompts[1]).toContain("Windows");
  expect(await sandboxCommand("", ["deny", "old.example"], r.io)).toBe(0);
  expect(r.calls).toEqual([["sandbox.deny", { domain: "old.example" }]]);
  expect(r.lines.join("\n")).toContain("example.org");
});

test("confirmed changes forward only the expected parameters and display the returned state", async () => {
  const r = ownerHarness(
    {
      "sandbox.allow": ok({ ...status, allow_domains: [".example.org"] }),
      "sandbox.unlabel": ok({ ...status, labels: false }),
    },
    true,
  );
  expect(await sandboxCommand("", ["allow", "*.example.org"], r.io)).toBe(0);
  expect(await sandboxCommand("", ["unlabel"], r.io)).toBe(0);
  expect(r.calls).toEqual([
    ["sandbox.allow", { domain: "*.example.org" }],
    ["sandbox.unlabel", {}],
  ]);
  expect(r.lines.join("\n")).toContain(".example.org");
  expect(r.lines.join("\n")).toContain("Windows labels: none detected");
});

test("without --details it says in plain words where commands run", async () => {
  const r = ownerHarness({ "sandbox.status": ok(status) });
  expect(await sandboxCommand("", [], r.io)).toBe(0);
  const text = r.lines.join("\n");
  expect(text).toMatch(/your commands +in the sandbox of this computer/);
  expect(text).toMatch(/messaging apps +are refused/);
  expect(text).toContain("refused just now: blocked.example:443");
  expect(text).not.toContain("Native tier limits");
});

test("incorrect or unsafe arguments fail before prompting or contacting an engine", async () => {
  const r = ownerHarness({}, true);
  for (const args of [
    ["allow"],
    ["deny", "--yes"],
    ["allow", "https://example.org"],
    ["status", "extra"],
    ["vm", "setup"],
    ["vm", "status", "extra"],
    ["unlabel", "--yes"],
    ["allow", "example.org", "--yes"],
    ["set", "off"],
    ["jobs"],
    ["jobs", "maybe"],
    ["jobs", "on", "--yes"],
    ["allow", "x\ny"],
  ])
    expect(await sandboxCommand("", args, r.io)).toBe(2);
  expect(r.calls).toEqual([]);
  expect(r.prompts).toEqual([]);
});

test("status handles an unsupported platform and sanitizes rejected hosts", async () => {
  const r = ownerHarness({
    "sandbox.status": ok({
      ...status,
      labels: null,
      native: { ready: false, hint: "install the helper" },
      blocked: [{ host: "\x1b[31mblocked.example\r", port: 80, at_ms: 1000 }],
    }),
  });
  expect(await sandboxCommand("", [], r.io)).toBe(0);
  const text = r.lines.join("\n");
  expect(text).toContain("install the helper");
  expect(text).not.toContain("Windows labels");
  expect(text).not.toContain("\x1b");
  expect(text).not.toContain("\r");
});

test("an old engine or a refused change fails with guidance", async () => {
  const r = ownerHarness({
    "sandbox.status": err({ kind: "rpc", code: -32601, message: "method not found" }),
    "sandbox.deny": err({ kind: "rpc", message: "config read only" }),
  });
  expect(await sandboxCommand("", [], r.io)).toBe(1);
  expect(await sandboxCommand("", ["deny", "old.example"], r.io)).toBe(1);
  expect(r.errors[0]).toContain("older than this command");
  expect(r.errors[1]).toContain("config read only");
  expect(r.lines).toEqual([]);
});

test("vm status reports availability and active choices without changing or printing proxy rules", async () => {
  const r = ownerHarness({ "sandbox.status": ok(status) });
  expect(await sandboxCommand("", ["vm", "status"], r.io)).toBe(0);
  expect(r.calls).toEqual([["sandbox.status", {}]]);
  expect(r.prompts).toEqual([]);
  const text = r.lines.join("\n");
  expect(text).toContain("VM: unavailable");
  expect(text).toContain("Image missing");
  expect(text).toContain("Local commands: native");
  expect(text).toContain("Chat-platform commands: refused");
  expect(text).not.toContain("blocked.example");
  if (process.platform === "win32") {
    expect(text).toContain("initrd.img");
    expect(text).toContain("512 MiB");
    expect(text).toContain(".vhdx");
    expect(text).toContain("session ends");
  }
});

test("vm status distinguishes an available VM from a local native preference", async () => {
  const r = ownerHarness({
    "sandbox.status": ok({
      ...status,
      vm: false,
      local: { tier: "native", why: "Selected by owner" },
      vm_tier: { ready: true, why: "ready" },
      chat_platform: { tier: "vm", why: "Isolated" },
    }),
  });
  expect(await sandboxCommand("", ["vm", "status"], r.io)).toBe(0);
  const text = r.lines.join("\n");
  expect(text).toContain("VM: ready");
  expect(text).toContain("Local commands: native");
  expect(text).toContain("Chat-platform commands: vm");
});

const files = [
  { name: "kernel", bytes: 12, sha256: "a".repeat(64) },
  { name: "initrd.img", bytes: 34, sha256: "b".repeat(64) },
];

test("setup reviews both images and never mutates on cancellation", async () => {
  const before = { ...status, vm_setup: { installed: false, files } };
  const r = ownerHarness({ "sandbox.status": ok(before) });
  expect(await sandboxCommand("", ["vm", "setup", "C:\\image"], r.io)).toBe(1);
  expect(r.calls).toEqual([["sandbox.status", {}]]);
  for (const pin of files) expect(r.lines.join("\n")).toContain(pin.sha256);
  expect(r.prompts[0]).toContain("C:\\image");
});

test("VM changes send only reviewed pins and explicit confirmation", async () => {
  const before = { ...status, vm_setup: { installed: false, files } };
  const after = { ...before, vm_setup: { installed: true, files } };
  const r = ownerHarness({ "sandbox.status": ok(before), "sandbox.vm_setup": ok(after) }, true);
  expect(await sandboxCommand("", ["vm", "setup", "C:\\image"], r.io)).toBe(0);
  expect(r.calls[1]).toEqual(["sandbox.vm_setup", { source: "C:\\image", files, confirm: true }]);
  const remove = ownerHarness(
    { "sandbox.status": ok(after), "sandbox.vm_remove": ok({ ...before, removed: ["kernel"] }) },
    true,
  );
  expect(await sandboxCommand("", ["vm", "remove"], remove.io)).toBe(0);
  expect(remove.calls[1]).toEqual(["sandbox.vm_remove", { confirm: true }]);
  expect(remove.prompts[0]).toContain("/tmp");
  expect(remove.lines).toContain("Removed kernel");
});

test("jobs may start programs after reading the web only when a person says so", async () => {
  const no = ownerHarness({});
  expect(await sandboxCommand("", ["jobs", "on"], no.io)).toBe(1);
  expect(no.prompts[0]).toContain("send your files out");
  expect(no.calls).toEqual([]);

  const yes = ownerHarness({ "config.set": ok({}) }, true);
  expect(await sandboxCommand("", ["jobs", "on"], yes.io)).toBe(0);
  expect(await sandboxCommand("", ["jobs", "off"], yes.io)).toBe(0);
  expect(yes.prompts.length).toBe(1);
  expect(yes.calls).toEqual([
    ["config.set", { path: "tools.jobs_run_programs", value: true }],
    ["config.set", { path: "tools.jobs_run_programs", value: false }],
  ]);
});

test("status says it only where the network isn't held", async () => {
  for (const [value, says] of [
    [false, true],
    [null, false],
  ] as const) {
    const r = ownerHarness({ "sandbox.status": ok({ ...status, jobs_run_programs: value }) });
    await sandboxCommand("", [], r.io);
    expect(r.lines.join("\n").includes("start no programs once they read the web")).toBe(says);
  }
});

test("the projects that build outside are listed, and one is taken back", async () => {
  const both = ["D:/shop", "D:/my notes"];
  const r = ownerHarness({
    "sandbox.status": ok({ ...status, builds_outside: both }),
    "sandbox.builds_off": ok({ ...status, builds_outside: ["D:/shop"] }),
  });
  expect(await sandboxCommand("", ["builds"], r.io)).toBe(0);
  expect(r.lines.join("\n")).toContain("D:/my notes");
  expect(await sandboxCommand("", ["builds", "off", "D:/my", "notes"], r.io)).toBe(0);
  expect(r.calls.at(-1)).toEqual(["sandbox.builds_off", { folder: "D:/my notes" }]);
  expect(await sandboxCommand("", ["builds", "off"], r.io)).toBe(2);
});
