// Profiles from the terminal: made, renamed, deleted and given a picture.
import { afterEach, beforeEach, expect, spyOn, test } from "bun:test";
import { mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { agentsCommand } from "@features/agents/cli/agentsCommand.ts";
import type { IRpcClient } from "@shared/kernel/contracts.ts";
import { personaProfiles } from "./personaProfiles.ts";

let dir: string;
let photo: string;
beforeEach(() => {
  dir = mkdtempSync(join(tmpdir(), "regent-picture-"));
  photo = join(dir, "me.png");
  writeFileSync(photo, "png!");
});
afterEach(() => rmSync(dir, { recursive: true, force: true }));

/** Runs it against an engine with `default` and `work`, `work` being active. */
async function run(
  args: string[],
  sure = false,
  command = (c: IRpcClient) => personaProfiles(c, args, async () => sure),
) {
  const io = [process.stdout, process.stderr].map((stream) =>
    spyOn(stream, "write").mockImplementation(() => true),
  );
  const calls: Array<[string, unknown]> = [];
  const call = async (method: string, params: unknown) => {
    if (method === "profile.list") {
      return { ok: true, value: { profiles: ["default", "work"], active: "work" } };
    }
    calls.push([method, params]);
    return JSON.stringify(params).includes("nope")
      ? { ok: false, error: { code: -32602, message: "there is no profile named 'nope'" } }
      : { ok: true, value: { active: "default" } };
  };
  try {
    const code = await command({ call } as unknown as IRpcClient);
    const said = io.flatMap((s) => s.mock.calls.map((c) => String(c[0]))).join("");
    return { code, calls, said };
  } finally {
    for (const s of io) s.mockRestore();
  }
}

test("the list says who is active, and what is a profile's own", async () => {
  const { code, said } = await run(["list"]);
  expect(code).toBe(0);
  expect(said).toContain("Regent himself");
  expect(said).toMatch(/work.*active/);
  expect(said).toContain("shared by all profiles: memories, chats");
});

test("a rename sends both names", async () => {
  const { code, calls } = await run(["rename", "work", "office"]);
  expect([code, calls]).toEqual([0, [["profile.rename", { name: "work", to: "office" }]]]);
});

test("deleting asks first, and says what goes and what stays", async () => {
  const no = await run(["delete", "work"], false);
  expect([no.code, no.calls]).toEqual([1, []]);
  expect(no.said).toContain("what it knows about you");
  expect(no.said).toContain("memories and chats stay");
  const gone: typeof no.calls = [["profile.delete", { name: "work" }]];
  const yes = await run(["delete", "work"], true);
  expect([yes.code, yes.calls]).toEqual([0, gone]);
  expect(yes.said).toContain("Now active");
  expect((await run(["delete", "work", "--force"])).calls).toEqual(gone);
});

test("what the engine refuses fails, in its words", async () => {
  const { code, said } = await run(["delete", "nope"]);
  expect(code).toBe(1);
  expect(said).toContain("no profile named 'nope'");
});

test("a picture is sent as a file, for a profile or an agent, and taken away", async () => {
  const sent = { photo: Buffer.from("png!").toString("base64") };
  const profile = await run(["picture", "work", photo]);
  expect(profile.calls).toEqual([["picture.set", { owner: "profile", name: "work", ...sent }]]);
  const agent = await run([], false, (c) => agentsCommand(c, ["picture", "rev", photo]));
  expect(agent.calls).toEqual([["picture.set", { owner: "agent", name: "rev", ...sent }]]);
  const away = await run(["picture", "work", "remove"]);
  expect(away.calls).toEqual([["picture.set", { owner: "profile", name: "work", remove: true }]]);
  const missing = await run(["picture", "work", join(dir, "none.png")]);
  expect([missing.code, missing.calls]).toEqual([1, []]);
});

test("half a command gets its usage, and nothing is sent", async () => {
  for (const args of [["rename", "work"], ["delete"], ["create"], ["picture", "work"]]) {
    const { code, calls, said } = await run(args);
    expect([args, code, calls]).toEqual([args, 2, []]);
    expect(said).toContain("usage: regent profile");
  }
});
