import { afterAll, expect, test } from "bun:test";
import { existsSync } from "node:fs";
import { join } from "node:path";
import { CLI } from "../data/fakeRegent.ts";
import { cleanUp } from "../data/updateHarness.ts";
import { lastingPath } from "./context.ts";
import { installation } from "./updateFixture.ts";

afterAll(cleanUp);

test("what starts at login goes through the launcher, not one version's program", () => {
  const { bin, versions, context } = installation();
  const launcher = join(bin, process.platform === "win32" ? "regent.cmd" : "regent");
  for (const exe of [join(bin, CLI), join(versions, "0.3.0", CLI)]) {
    const where = { ...context.where, exe, pin: "an engine" };
    // Linux and macOS get a launcher with the first update.
    expect(lastingPath(where)).toBe(existsSync(launcher) ? launcher : exe);
  }
});

test("an app install or a source run has no launcher and keeps its own path", () => {
  const { context } = installation();
  const exe = join("elsewhere", CLI);
  expect(lastingPath({ ...context.where, exe })).toBe(exe);
});
