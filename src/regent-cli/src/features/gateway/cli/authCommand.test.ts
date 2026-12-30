import { afterEach, beforeEach, expect, test } from "bun:test";
import { mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { authCommand } from "./authCommand.ts";

const before = Bun.env.REGENT_HOME;
let home: string;
const saved = () => JSON.parse(readFileSync(join(home, "gateway-auth.json"), "utf8"));

beforeEach(() => {
  home = mkdtempSync(join(tmpdir(), "regent-auth-"));
  Bun.env.REGENT_HOME = home;
});

afterEach(() => {
  if (before === undefined) delete Bun.env.REGENT_HOME;
  else Bun.env.REGENT_HOME = before;
  rmSync(home, { recursive: true, force: true });
});

test("operator makes a guest an operator and keeps everyone else", () => {
  writeFileSync(
    join(home, "gateway-auth.json"),
    JSON.stringify({ allowlist: ["slack:A"], paired: ["telegram:1", "telegram:2"] }),
  );
  expect(authCommand("", ["operator", "telegram:1"])).toBe(0);
  expect(saved()).toEqual({
    allowlist: ["slack:A"],
    operators: ["telegram:1"],
    paired: ["telegram:2"],
  });
});

test("operator works before anyone was paired, and wants platform:id", () => {
  expect(authCommand("", ["operator", "telegram:1"])).toBe(0);
  expect(saved().operators).toEqual(["telegram:1"]);
  for (const wrong of [undefined, "1234", "telegram:", "email:me@x.com"]) {
    expect(authCommand("", wrong ? ["operator", wrong] : ["operator"])).toBe(1);
  }
});

test("revoke takes away an operator too", () => {
  authCommand("", ["operator", "telegram:1"]);
  expect(authCommand("", ["revoke", "telegram:1"])).toBe(0);
  expect(saved()).toEqual({ allowlist: [], operators: [], paired: [] });
});
