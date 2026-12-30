import { expect, test } from "bun:test";
import { resolve } from "node:path";
import { EXIT } from "@app/cli/exit.ts";
import { ownerHarness } from "@app/cli/ownerHarness.ts";
import { ok } from "@shared/kernel/result.ts";
import { libraryCommand } from "./libraryCommand.ts";

const quote = { name: "trip.md", bytes: 5_000, reads: 1_600, writes: 16_000, model: "some-model" };
const added = { source: "trip.md", pages: ["Cebu", "Ferries"], read: 1_500, wrote: 300 };

// The engine as it answers `library.add`: a price first, the pages after a yes.
function engine(yes = false) {
  const h = ownerHarness({}, yes);
  h.io.withClient = (_, run) =>
    run({
      async call<T>(method: string, params: Record<string, unknown> = {}) {
        h.calls.push([method, params]);
        return ok((params.yes ? added : quote) as T);
      },
      onNotification: () => () => undefined,
      close: async () => {},
    });
  return h;
}

test("add shows the size and the cost, and sends nothing without a yes", async () => {
  const h = engine(false);
  expect(await libraryCommand("default", ["add", "trip.md"], h.io)).toBe(EXIT.failure);
  expect(h.calls).toEqual([["library.add", { path: resolve("trip.md") }]]);
  expect(h.lines.join("\n")).toContain("trip.md: 4.9 KB");
  expect(h.lines.join("\n")).toContain("about 1,600 tokens to read");
  expect(h.lines.join("\n")).toContain("up to 16,000 to write");
  expect(h.prompts[0]).toContain("some-model");
  expect(h.errors[0]).toContain("--yes");
});

test("a yes, asked or given, adds it", async () => {
  for (const [args, yes] of [
    [["add", "trip.md"], true],
    [["add", "trip.md", "--yes"], false],
  ] as const) {
    const h = engine(yes);
    expect(await libraryCommand("default", args, h.io)).toBe(EXIT.ok);
    expect(h.calls.map(([, params]) => params.yes)).toEqual([undefined, true]);
    expect(h.lines.join("\n")).toContain("about 1,600 tokens");
    expect(h.lines.join("\n")).toContain("Cebu, Ferries");
    expect(h.prompts.length).toBe(yes ? 1 : 0);
  }
});

test("a small note is counted in bytes", async () => {
  const h = ownerHarness({ "library.add": ok({ ...quote, bytes: 39 }) });
  await libraryCommand("default", ["add", "trip.md"], h.io);
  expect(h.lines[0]).toStartWith("trip.md: 39 bytes, about");
});

test("an address is sent as it is, and a known source costs nothing", async () => {
  const h = ownerHarness({ "library.add": ok({ already: "trip.md" }) }, true);
  const at = "https://example.org/trip";
  expect(await libraryCommand("default", ["add", at], h.io)).toBe(EXIT.ok);
  expect(h.calls).toEqual([["library.add", { path: at }]]);
  expect(h.lines).toEqual(["Already in the Library: trip.md"]);
  expect(h.prompts).toEqual([]);
});

test("list names the folder, the pages and the sources", async () => {
  const h = ownerHarness({
    "library.list": ok({ folder: "/home/library", pages: ["Cebu"], sources: ["a\u001b[2J.md"] }),
  });
  expect(await libraryCommand("default", [], h.io)).toBe(EXIT.ok);
  const shown = h.lines.join("\n");
  expect(shown).toContain("/home/library");
  expect(shown).toContain("Cebu");
  expect(shown).toContain("a\uFFFD[2J.md");
});

test("show prints a page and can't be used to drive the terminal", async () => {
  const h = ownerHarness({ "library.show": ok({ text: "# Cebu\n\n- An\u001b[2J island.\n" }) });
  expect(await libraryCommand("default", ["show", "Cebu", "City"], h.io)).toBe(EXIT.ok);
  expect(h.calls).toEqual([["library.show", { page: "Cebu City" }]]);
  expect(h.lines).toEqual(["# Cebu", "", "- An\uFFFD[2J island."]);
});

const broken = { kind: "dead_link", pages: ["Cebu"], text: 'Links to "Gone\u001b[2J".' };
const newer = { kind: "outdated", pages: ["Cebu", "Ferries"], text: "The price changed." };

// The engine as it answers `library.check`: free, then a price, then the model.
function checker(yes = false, found: readonly unknown[] = [broken]) {
  const h = ownerHarness({}, yes);
  h.io.withClient = (_, run) =>
    run({
      async call<T>(method: string, params: Record<string, unknown> = {}) {
        h.calls.push([method, params]);
        if (params.yes) return ok({ findings: [newer], read: 1_500, wrote: 300 } as T);
        return ok((params.deep ? quote : { findings: found }) as T);
      },
      onNotification: () => () => undefined,
      close: async () => {},
    });
  return h;
}

test("check lists what it finds, and asks no model", async () => {
  const h = checker(true);
  expect(await libraryCommand("default", ["check"], h.io)).toBe(EXIT.ok);
  expect(h.calls).toEqual([["library.check", {}]]);
  expect(h.lines[0]).toBe('Cebu: Links to "Gone\uFFFD[2J".');
  expect(h.lines.join("\n")).toContain("--deep");
  expect(h.prompts).toEqual([]);
});

test("check says so when there is nothing to find", async () => {
  const h = checker(false, []);
  expect(await libraryCommand("default", ["check"], h.io)).toBe(EXIT.ok);
  expect(h.lines[0]).toContain("No broken links");
});

test("check --deep shows the cost, and asks the model nothing without a yes", async () => {
  const h = checker(false);
  expect(await libraryCommand("default", ["check", "--deep"], h.io)).toBe(EXIT.failure);
  expect(h.calls.map(([, params]) => params)).toEqual([{}, { deep: true }]);
  expect(h.lines[0]).toStartWith("Cebu: ");
  expect(h.lines.join("\n")).toContain("about 1,600 tokens to read and up to 16,000 to write");
  expect(h.prompts[0]).toContain("some-model");
  expect(h.errors[0]).toContain("--yes");
});

test("a yes, asked or given, has the model compare the pages", async () => {
  for (const [args, yes] of [
    [["check", "--deep"], true],
    [["check", "--yes", "--deep"], false],
  ] as const) {
    const h = checker(yes);
    expect(await libraryCommand("default", args, h.io)).toBe(EXIT.ok);
    expect(h.calls.at(-1)).toEqual(["library.check", { deep: true, yes: true }]);
    expect(h.lines).toContain("Cebu, Ferries: The price changed.");
    expect(h.lines.at(-1)).toContain("1,500");
    expect(h.prompts.length).toBe(yes ? 1 : 0);
  }
});

test("a wrong use never starts the engine", async () => {
  for (const args of [
    ["add"],
    ["add", "a.md", "b.md"],
    ["add", "a.md", "--force"],
    ["show"],
    ["list", "x"],
    ["remove", "x"],
    ["check", "Cebu"],
    ["check", "--yes"],
    ["list", "--deep"],
  ]) {
    const h = engine(true);
    expect(await libraryCommand("default", args, h.io)).toBe(EXIT.usage);
    expect(h.calls).toEqual([]);
    expect(h.errors.length).toBe(1);
  }
});
