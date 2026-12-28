import { afterAll, describe, expect, test } from "bun:test";
import { readdirSync, rmSync } from "node:fs";
import { join } from "node:path";
import { CLI, fakeCopy } from "./fakeRegent.ts";
import { configProblem, inspect } from "./programs.ts";
import { cleanUp, put, temp } from "./updateHarness.ts";

afterAll(cleanUp);

const SLOW = 120_000;

describe("inspect", () => {
  test(
    "starts both programs and reports the version and database format they give",
    async () => {
      const dir = fakeCopy(temp(), { version: "0.3.0", schema: 13 });
      const before = readdirSync(dir);
      expect(await inspect(dir)).toEqual({ version: "0.3.0", storeSchema: 13 });
      expect(readdirSync(dir)).toEqual(before);
    },
    SLOW,
  );

  test(
    "an engine that doesn't say its database format is reported as unknown",
    async () => {
      const dir = fakeCopy(temp(), { version: "0.3.0" });
      expect((await inspect(dir)).storeSchema).toBeNull();
    },
    SLOW,
  );

  test(
    "passes on the reason when the engine or the command line doesn't start",
    async () => {
      const dir = fakeCopy(temp(), { version: "0.3.0", broken: "MSVCP140_1.dll was not found" });
      await expect(inspect(dir)).rejects.toThrow("MSVCP140_1.dll");
      rmSync(join(dir, CLI));
      put(dir, CLI, "not a program");
      await expect(inspect(dir)).rejects.toThrow("regent-cli");
    },
    SLOW,
  );
});

test(
  "configProblem asks the engine of that folder about the settings of that home",
  () => {
    const dir = fakeCopy(temp(), { version: "0.3.0", rejects: "wormhole" });
    const home = temp();
    expect(configProblem(dir, home)).toBeNull();
    put(home, "config.yaml", "wormhole: 1\n");
    expect(configProblem(dir, home)).toContain("wormhole");
  },
  SLOW,
);
