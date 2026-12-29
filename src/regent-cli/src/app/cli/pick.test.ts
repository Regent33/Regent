import { expect, spyOn, test } from "bun:test";
import { idOf, matching } from "./pick.ts";

const rows = [
  { id: "job_ab12cd34", name: "Standup" },
  { id: "job_ab12ff00", name: "News" },
  { id: "job_99aa0011", name: "news" },
  { id: "job_77770000", name: "ab1" },
];
const ids = (typed: string) => matching(rows, typed).map((r) => r.id.slice(4));

test("a whole id, a name in any case, or the start of an id", () => {
  expect(ids("job_ab12cd34")).toEqual(["ab12cd34"]);
  expect(ids("standup")).toEqual(["ab12cd34"]);
  expect(ids("job_99")).toEqual(["99aa0011"]);
  expect(ids("99aa")).toEqual(["99aa0011"]);
  expect(ids("ab12")).toEqual(["ab12cd34", "ab12ff00"]);
  expect(ids("News")).toEqual(["ab12ff00", "99aa0011"]);
  expect(ids("ab1")).toEqual(["77770000"]); // a name before the start of an id
  expect(ids("nope")).toEqual([]);
  // What every id begins with, and one letter, name nothing in particular.
  expect(ids("job_")).toEqual([]);
  expect(ids("a")).toEqual([]);
});

test("several matches are listed and none is taken; no match goes on as typed", () => {
  const err = spyOn(process.stderr, "write").mockImplementation(() => true);
  try {
    expect(idOf(rows, "news")).toBeUndefined();
    const said = err.mock.calls.map((c) => String(c[0])).join("");
    expect(said).toContain("job_ab12ff00  News");
    expect(said).toContain("job_99aa0011  news");
    expect(idOf(rows, "nope")).toBe("nope");
    expect(idOf(rows, "standup")).toBe("job_ab12cd34");
  } finally {
    err.mockRestore();
  }
});

test("the start of a name isn't enough, but says what was meant", () => {
  const rows = [{ id: "t_1a2b", name: "Buy milk" }];
  expect(idOf(rows, "Buy milk")).toBe("t_1a2b");
  expect(idOf(rows, "Buy")).toBeUndefined();
  expect(idOf(rows, "Sell")).toBe("Sell");
});
