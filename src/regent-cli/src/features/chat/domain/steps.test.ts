import { expect, test } from "bun:test";
import { short, stepOf } from "./steps.ts";

test("a step says what it works on, without the folder that is open", () => {
  const on = (args: object) =>
    short(stepOf({ args_summary: JSON.stringify(args) }).on ?? "", "D:\\work");
  expect(on({ path: "D:\\work\\src\\a.ts" })).toBe("src\\a.ts");
  expect(on({ path: "\\\\?\\D:\\work\\b.ts" })).toBe("b.ts");
  expect(on({ path: "C:\\else\\c.ts" })).toBe("C:\\else\\c.ts");
  expect(on({ command: "bun test\nsecond line" })).toBe("bun test");
  expect(stepOf({ args_summary: '{"path":"cut of' }).on).toBeUndefined();
});

test("a change shows its first lines and how many more there are", () => {
  const replace = {
    kind: "replace",
    path: "a.ts",
    before: "one\ntwo\nfour",
    after: "one\n2\nfour",
  };
  expect(stepOf({ args_detail: replace })).toEqual({
    on: "a.ts",
    adds: 1,
    dels: 1,
    lines: [
      { sign: "-", text: "two" },
      { sign: "+", text: "2" },
    ],
    more: 0,
  });
  const write = stepOf({ args_detail: { kind: "write", path: "b.ts", after: "x\n".repeat(20) } });
  expect([write.adds, write.lines?.length, write.more]).toEqual([20, 8, 12]);
  const patch = "*** Begin Patch\n*** Update File: c.ts\n@@\n same\n-old\n+new\n*** End Patch";
  expect(stepOf({ args_detail: { kind: "patch", patch } })).toMatchObject({
    on: "c.ts",
    adds: 1,
    dels: 1,
  });
});
