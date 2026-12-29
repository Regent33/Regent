import { afterAll, describe, expect, test } from "bun:test";
import { existsSync, mkdirSync, readdirSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { unpack } from "./unpack.ts";
import { cleanUp, type Item, KINDS, put, temp } from "./updateHarness.ts";

afterAll(cleanUp);

const GOOD: Item[] = [
  { name: "regent-cli", data: "new cli" },
  { name: "regent-deacon", data: "new engine" },
  { name: "libonnxruntime.so.1.17.1", data: "library" },
];

for (const { ext, pack } of KINDS) {
  const run = async (items: Item[], bytes = pack(items)) => {
    const dir = temp();
    const into = join(dir, "0.3.0.staging");
    mkdirSync(into);
    const archive = put(dir, `a.${ext}`, bytes);
    return { dir, into, done: unpack(archive, into) };
  };

  describe(`unpack ${ext}`, () => {
    test("writes the programs and libraries of a good archive", async () => {
      const { into, done } = await run(GOOD);
      await done;
      expect(readdirSync(into).sort()).toEqual(GOOD.map((i) => i.name).sort());
      expect(readFileSync(join(into, "regent-deacon"), "utf8")).toBe("new engine");
    });

    for (const [what, item, says] of [
      ["a ../ path", { name: "../regent-evil", data: "x" }, "outside"],
      ["a hidden ../ path", { name: "sub/../../regent-evil", data: "x" }, "outside"],
      ["an absolute path", { name: "/tmp/regent-evil", data: "x" }, "outside"],
      ["a drive path", { name: "C:\\regent-evil", data: "x" }, "outside"],
      ["a subfolder", { name: "sub/regent-evil", data: "x" }, "sub/regent-evil"],
      ["a file nobody expects", { name: "run-me.ps1", data: "x" }, "run-me.ps1"],
      ["a link", { name: "regent-gateway", type: "2" }, "link"],
      ["the same name twice", { name: "Regent-Deacon", data: "x" }, "Regent-Deacon"],
      ["a huge file", { name: "regent-gateway", data: "x", claims: 700_000_000 }, "too large"],
      ["a file bigger than it says", { name: "regent-big", data: "x".repeat(9000), claims: 9 }, ""],
    ] as const) {
      test(`refuses ${what} and writes nothing outside its folder`, async () => {
        const { dir, done } = await run([...GOOD, item]);
        const error = await done.then(
          () => null,
          (e: Error) => e,
        );
        expect(error?.message ?? "nothing was refused").toContain(says);
        expect(error).not.toBeNull();
        expect(readdirSync(dir).sort()).toEqual(["0.3.0.staging", `a.${ext}`]);
        expect(existsSync("/tmp/regent-evil")).toBe(false);
      });
    }

    test("refuses an archive without the engine", async () => {
      const { done } = await run([{ name: "regent-cli", data: "x" }]);
      await expect(done).rejects.toThrow("regent-deacon");
    });

    test("refuses an archive that was cut off", async () => {
      const whole = pack(GOOD);
      const { done } = await run(GOOD, whole.subarray(0, whole.length - 30));
      await expect(done).rejects.toThrow();
    });
  });
}

test("skips the notes macOS adds, and refuses a renamed long path", async () => {
  const { pack } = KINDS[1];
  const dir = temp();
  const go = async (name: string, items: Item[]) => {
    const into = join(dir, name);
    mkdirSync(into);
    writeFileSync(join(dir, `${name}.tar.gz`), pack(items));
    await unpack(join(dir, `${name}.tar.gz`), into);
    return readdirSync(into).sort();
  };
  const root = { name: "./", type: "5" };
  const dotted = GOOD.map((i) => ({ ...i, name: `./${i.name}` }));
  const harmless = { name: "PaxHeader", type: "x", data: "20 LIBARCHIVE.a=bbb\n" };
  const notes = { name: "./._regent-cli", data: "finder" };
  expect(await go("mac", [root, harmless, notes, ...dotted])).toEqual(
    GOOD.map((i) => i.name).sort(),
  );
  const renamed = { name: "PaxHeader", type: "x", data: "23 path=../regent-evil\n" };
  await expect(go("renamed", [renamed, ...GOOD])).rejects.toThrow();
});
