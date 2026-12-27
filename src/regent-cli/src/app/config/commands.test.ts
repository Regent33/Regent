import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { helpText } from "@app/cli/help.ts";
import { CHAT_SLASH, matchSlash, SLASH_COMMANDS } from "./commands.ts";

test("matchSlash opens only on a bare /prefix and filters by name", () => {
  expect(matchSlash("hello")).toBeNull(); // no leading slash → no menu
  expect(matchSlash("/voice status")).toBeNull(); // a space → past the command word
  expect(matchSlash("/")).toEqual(SLASH_COMMANDS); // bare slash lists everything
  expect(matchSlash("/vo")?.map((c) => c.name)).toEqual(["voice"]);
  expect(matchSlash("/St")?.map((c) => c.name)).toContain("status"); // case-insensitive
  expect(matchSlash("/zzz")).toEqual([]); // no match → empty (menu stays closed)
});

// Workers T3: `regent jobs` existed since W9 but no chat menu offered it.
test("jobs is in the slash menu", () => {
  expect(SLASH_COMMANDS.map((c) => c.name)).toContain("jobs");
});

test("every slash command has a non-empty description", () => {
  for (const c of SLASH_COMMANDS) {
    expect(c.name).toMatch(/^[a-z]+$/);
    expect(c.description.length).toBeGreaterThan(0);
  }
});

// A name in the menu with nothing behind it answered "unknown command".
test("every slash command is handled in the chat or by the CLI", () => {
  const cases = (file: string) =>
    [...readFileSync(join(import.meta.dir, file), "utf8").matchAll(/case "([^"]+)":/g)].map(
      (m) => m[1],
    );
  const handled = new Set([
    "mcp", // ChatView hands it to useMcpCommands
    ...cases("../../features/chat/presentation/chatCommands.ts"),
    ...cases("../cli/router.ts"),
  ]);
  const offered = [...SLASH_COMMANDS.map((c) => c.name), ...CHAT_SLASH.map((c) => c.slice(1))];
  const typed = [...helpText().matchAll(/^ {2}\/([a-z]+)/gm)].map((m) => m[1] as string);
  expect(typed.length).toBeGreaterThan(5);
  expect([...offered, ...typed].filter((name) => !handled.has(name))).toEqual([]);
  // And what the chat handles is offered (`exit` is `quit` by another name).
  const menu = new Set(SLASH_COMMANDS.map((c) => c.name));
  const own = cases("../../features/chat/presentation/chatCommands.ts");
  expect(own.filter((name) => name !== "exit" && !menu.has(name ?? ""))).toEqual([]);
});
