import { expect, test } from "bun:test";
import { readable, wanted } from "./logsCommand.ts";

test("a log line reads as a time, how serious it is and what happened", () => {
  const line =
    "2026-12-25T20:30:01.855902+08:00  INFO regent_deacon::startup: sandbox: swept swept=0";
  expect(readable(line)).toBe("20:30:01  info   sandbox: swept swept=0");
  const spanned = "2026-12-25T20:30:01.8+08:00  WARN turn{id=3}: regent_agent: slow: 3 s";
  expect(readable(spanned)).toContain("20:30:01  warn ");
  expect(readable("  a line that belongs to the one before")).toBe(
    "  a line that belongs to the one before",
  );
});

test("only the lines as bad as asked for, with the words in them", () => {
  const error = "2026-12-26T08:01:09.5+08:00 ERROR regent_tools::shell: it broke";
  const warn = "2026-12-26T08:01:09.5+08:00  WARN regent_tools::error: slow";
  const info = "2026-12-26T08:01:09.5+08:00  INFO regent_tools::error: fine";
  const at = (level: string) => [error, warn, info].filter((l) => wanted(l, "", level));
  expect(at("error")).toEqual([error]);
  expect(at("warn")).toEqual([error, warn]);
  expect(at("")).toHaveLength(3);
  expect([error, warn].filter((l) => wanted(l, "BROKE"))).toEqual([error]);
});
