import { describe, expect, test } from "bun:test";
import { ok } from "@shared/kernel/result.ts";
import { gatekeeperCommand } from "./gatekeeperCommand.ts";
import { rig, status } from "./gatekeeperRig.ts";

describe("regent gatekeeper local", () => {
  const here = (model: string, options: string[]) =>
    status({
      backends: [
        {
          kind: "local",
          model,
          api_key_env: "",
          base_url: "",
          has_key: model !== "",
          breaker: "closed",
          running: true,
          model_options: options,
        },
      ],
    });

  test("takes the only installed model, with no online backup and no consent", async () => {
    const r = rig({ "gatekeeper.set": ok({}), "gatekeeper.status": ok(here("", ["qwen3:1.7b"])) });
    expect(await gatekeeperCommand(r.client, ["local"], r.io)).toBe(0);
    const sets = r.calls.filter((c) => c.method === "gatekeeper.set").map((c) => c.params);
    expect(sets).toEqual([
      { primary: "local", standby: "none" },
      { model: { backend: "local", value: "qwen3:1.7b" } },
    ]);
    expect(r.asked).toEqual([]);
  });

  test("lists several instead of guessing, and takes the one named", async () => {
    const several = ["a", "b"];
    const r = rig({ "gatekeeper.set": ok({}), "gatekeeper.status": ok(here("", several)) });
    await gatekeeperCommand(r.client, ["local"], r.io);
    expect(r.lines[0]).toBe("On this computer: a, b");
    expect(r.calls.filter((c) => c.method === "gatekeeper.set")).toHaveLength(1);
    await gatekeeperCommand(r.client, ["local", "b"], r.io);
    expect(r.calls.some((c) => JSON.stringify(c.params).includes('"value":"b"'))).toBe(true);
  });
});
