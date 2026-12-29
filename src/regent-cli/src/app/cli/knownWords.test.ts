// A mistyped word must be refused, not answered with a list and exit code 0.
import { expect, test } from "bun:test";
import { COMMANDS_BY_NAME } from "@app/config/commands.ts";
import { unknownWord } from "./knownWords.ts";

test("a word the command does not know is named, with the ones it does", () => {
  expect(unknownWord("cron", ["delete", "x"])).toContain('"delete"');
  expect(unknownWord("cron", ["delete", "x"])).toContain("remove");
  expect(unknownWord("status", ["now"])).toContain("takes no words");
});

test("known words, options and no word at all go through", () => {
  expect(unknownWord("cron", ["remove", "x"])).toBeNull();
  expect(unknownWord("sessions", ["--limit", "3"])).toBeNull();
  expect(unknownWord("cron", [])).toBeNull();
  expect(unknownWord("kanban", ["bogus"])).toBeNull(); // checks its own words
});

test("every word help offers is accepted", () => {
  for (const [name, spec] of Object.entries(COMMANDS_BY_NAME)) {
    const lines = [...(spec.subcommands ?? []).map(([w]) => `regent ${name} ${w}`)];
    for (const line of [...lines, ...(spec.usage ?? []), ...(spec.examples ?? [])]) {
      const m = new RegExp(`^regent ${name} ([a-z][a-z-]*)\\b`).exec(line);
      if (m?.[1]) expect([name, unknownWord(name, [m[1]])]).toEqual([name, null]);
    }
  }
});
