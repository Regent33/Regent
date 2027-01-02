import { expect, test } from "bun:test";
import { matchSlash } from "@app/config/commands.ts";
import { callsOwn } from "./useOwnCommands.ts";

const own = [{ name: "deploy", description: "Ship it" }];

test("a project's own command is offered and told from Regent's", () => {
  expect(matchSlash("/dep", own)?.map((c) => c.name)).toEqual(["deploy"]);
  expect(matchSlash("/dep")).toEqual([]);
  expect(callsOwn("Deploy to staging", own)).toBe(true);
  expect(callsOwn("deployed", own)).toBe(false);
  expect(callsOwn("status", own)).toBe(false);
});
