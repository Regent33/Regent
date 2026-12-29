import { expect, spyOn, test } from "bun:test";
import { EXIT } from "@app/cli/exit.ts";
import { runCli } from "@app/cli/router.ts";
import { COMMANDS_BY_NAME } from "@app/config/commands.ts";

test("the retired `regent call` starts nothing and says where calls are now", async () => {
  const err = spyOn(process.stderr, "write").mockImplementation(() => true);
  try {
    expect(await runCli(["call"])).toBe(EXIT.usage);
    const said = err.mock.calls.map((c) => String(c[0])).join("");
    expect(said).toContain("retired");
    expect(said).toContain("Butler");
  } finally {
    err.mockRestore();
  }
  expect(COMMANDS_BY_NAME.call).toBeUndefined();
});
