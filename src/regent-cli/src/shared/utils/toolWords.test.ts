import { expect, test } from "bun:test";
import { toolWords } from "./toolWords.ts";

test("a step is named in words, a connector's too", () => {
  expect(toolWords("terminal")).toBe("Run a command");
  expect(toolWords("memory_search")).toBe("Memory search");
  expect(toolWords("mcp__linear__create_issue")).toBe("Linear: create issue");
  expect(toolWords("constructor")).toBe("Constructor");
});
