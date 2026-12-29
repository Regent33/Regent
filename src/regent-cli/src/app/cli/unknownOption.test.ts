// An option nobody knows was dropped without a word: `agents list --jsn`
// printed a table and exit code 0, and the script read that as JSON.
import { expect, test } from "bun:test";
import { COMMAND_SPECS } from "@app/config/commands.ts";
import { unknownOption } from "./knownWords.ts";

test("every command refuses an option it does not know", () => {
  for (const { name } of COMMAND_SPECS) {
    expect([name, unknownOption(name, ["list", "--bogus"])]).not.toEqual([name, null]);
  }
});

test("the option somebody meant is named", () => {
  expect(unknownOption("agents", ["list", "--jsn"])).toBe(
    "unknown option: --jsn. Did you mean --json?   (regent agents --help)",
  );
  expect(unknownOption("jobs", ["--zzz"])).toBe("unknown option: --zzz   (regent jobs --help)");
  // Another name for the command, and `agents mom`, know the same options.
  expect(unknownOption("job", ["--all"])).toBeNull();
  expect(unknownOption("agents", ["mom", "create", "x", "--proposers", "a"])).toBeNull();
});

test("a value typed by mistake is never repeated, least of all a key", () => {
  expect(unknownOption("providers", ["add", "x", "--api-key=sk-live"])).not.toContain("sk-live");
  expect(unknownOption("mcp", ["add", "x", "--sk-live-1"])).not.toContain("sk-live");
  expect(unknownOption("gateway", ["setup", "slack", "--xoxb-1"])).not.toContain("xoxb");
  // These two say themselves how to hand a key over.
  expect(unknownOption("setup", ["--key", "sk-live"])).toBeNull();
  expect(unknownOption("voice", ["setup", "--key", "sk-live"])).toBeNull();
});

test("words and values are not options", () => {
  expect(unknownOption("about", ["set", "- likes tea"])).toBeNull();
  expect(unknownOption("kanban", ["create", "-- urgent: the menu"])).toBeNull();
  expect(unknownOption("cron", ["add", "--prompt", "--weird"])).toBeNull();
  expect(unknownOption("config", ["set", "x.y", "-5"])).toBeNull();
});

test("every option the help shows in a line is one it takes", () => {
  for (const { name, usage, examples, subcommands } of COMMAND_SPECS) {
    const lines = [...(usage ?? []), ...(examples ?? []), ...(subcommands ?? []).flat()];
    for (const line of lines) {
      // Not what is in quotes (somebody's words) or brackets (another command).
      for (const [option] of line
        .replace(/"[^"]*"|\([^)]*\)/g, "")
        .matchAll(/(?<![\w-])--[a-z][a-z-]*/g)) {
        // --space goes with every command and is taken out before.
        const taken =
          option === "--space"
            ? null
            : line.includes(`--arg=${option}`) || unknownOption(name, [option, "x"]);
        expect([name, option, taken || null]).toEqual([name, option, null]);
      }
    }
  }
});

// `kanban create "Buy milk" --agent` made the task without an agent, exit 0.
test("a forgotten value is said, and nothing is done", () => {
  const said = "--agent needs a value   (regent kanban --help)";
  expect(unknownOption("kanban", ["create", "Buy milk", "--agent"])).toBe(said);
  expect(unknownOption("kanban", ["create", "Buy milk", "--agent", "--json"])).toBe(said);
  expect(unknownOption("agents", ["create", "a1", "-d"])).toContain("-d needs a value");
  expect(unknownOption("ask", ["hi", "--session"])).toContain("--session needs a value");
  expect(unknownOption("kanban", ["create", "Buy milk", "--agent", "Ana"])).toBeNull();
});
