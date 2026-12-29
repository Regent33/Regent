// `regent keys lock | unlock` with a stand-in for the engine: made-up values, a
// temporary home. The real engine is covered by keysLock.int.test.ts.
import { afterEach, beforeEach, describe, expect, spyOn, test } from "bun:test";
import { mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { activeProviderKey } from "@features/doctor/diagnostics.ts";
import { locateBinary } from "@shared/infrastructure/deacon/locate.ts";
import {
  hasLockedKeys,
  isLocked,
  valueToSave,
  whyLocked,
} from "@shared/infrastructure/storage/keyLock.ts";
import { keysCommand } from "./keysCommand.ts";
import { lockKeys, unlockKeys } from "./keysLock.ts";

const LOCKED_LINE = "GROQ_API_KEY=enc:v1:bWFkZS11cA==";
let home: string;
let said: string[];
let spies: { mockRestore(): void }[];
const priorHome = process.env.REGENT_HOME;

beforeEach(() => {
  home = mkdtempSync(join(tmpdir(), "regent-keys-lock-"));
  process.env.REGENT_HOME = home;
  said = [];
  const keep = (text: unknown) => {
    said.push(String(text));
    return true;
  };
  spies = [
    spyOn(process.stdout, "write").mockImplementation(keep),
    spyOn(process.stderr, "write").mockImplementation(keep),
    spyOn(console, "log").mockImplementation(keep),
    spyOn(console, "error").mockImplementation(keep),
  ];
});

afterEach(() => {
  for (const spy of spies) spy.mockRestore();
  rmSync(home, { recursive: true, force: true });
  if (priorHome === undefined) delete process.env.REGENT_HOME;
  else process.env.REGENT_HOME = priorHome;
});

describe("regent keys lock", () => {
  test("says which keys, which settings, and what stayed readable", () => {
    writeFileSync(join(home, ".env.bak"), "old copy");
    const answer = {
      keys: ["GROQ_API_KEY"],
      settings: ["REGENT_WHISPER_LANG"],
      commented: ["X_KEY"],
    };
    expect(lockKeys(home, () => answer, "win32")).toBe(0);
    const text = said.join("\n");
    for (const word of ["1 locked: GROQ_API_KEY", "REGENT_WHISPER_LANG", "X_KEY", ".env.bak"]) {
      expect(text).toContain(word);
    }
    expect(text).toContain("does not stop a program that already runs as your Windows user");
  });

  test("says on macOS and Linux what that system asks", () => {
    const ask = () => ({ keys: ["GROQ_API_KEY"] });
    expect(lockKeys(home, ask, "darwin")).toBe(0);
    expect(said.join("\n")).toContain("Always Allow");
    expect(lockKeys(home, ask, "linux")).toBe(0);
    expect(said.join("\n")).toContain("not over SSH");
    expect(said.join("\n")).not.toContain("Windows");
  });

  test("a refusal says the file is as it was", () => {
    const ask = () => {
      throw new Error("EXA_API_KEY is locked and can't be opened here");
    };
    expect(lockKeys(home, ask, "win32")).toBe(1);
    expect(unlockKeys(home, ask)).toBe(1);
    expect(said.join("\n")).toContain("as it was: EXA_API_KEY");
  });

  test("list shows a locked key without any part of it", () => {
    writeFileSync(join(home, ".env"), `${LOCKED_LINE}\n`);
    expect(keysCommand("", ["list"])).toBe(0);
    const text = said.join("\n");
    expect(text).toContain("set (locked)");
    expect(text).toContain("keys are locked");
    expect(text).not.toContain("cA==");
  });
});

describe("a locked file", () => {
  test("is told from a plain one, comments aside", () => {
    expect(hasLockedKeys(["A_KEY=plain", `# ${LOCKED_LINE}`])).toBe(false);
    expect(hasLockedKeys([LOCKED_LINE])).toBe(true);
    expect(hasLockedKeys(['A_KEY = "enc:v1:AAAA"'])).toBe(true);
    expect(isLocked('"enc:v1:AAAA"')).toBe(true);
    // Locked on a Mac or on Linux, also when the file is looked at elsewhere.
    expect(hasLockedKeys(["A_KEY=enc:k1:AAAA"])).toBe(true);
    expect(isLocked(' "enc:k1:AAAA"')).toBe(true);
    expect(isLocked("enc:v2:AAAA")).toBe(false);
  });

  test("gets a new key locked by the engine, or no key at all", () => {
    const path = join(home, ".env");
    const save = (value: unknown) =>
      valueToSave(path, [LOCKED_LINE], "EXA_API_KEY", "made-up", (_home, args) => {
        // Locked under the name it is saved as: off Windows it opens under no other.
        expect(args).toEqual(["seal", "EXA_API_KEY"]);
        return { value };
      });
    expect(save("enc:v1:AAAA")).toBe("enc:v1:AAAA");
    expect(save(null)).toBe("made-up");
    expect(() => save("made-up")).toThrow(/was not saved/);
    expect(valueToSave(path, ["A_KEY=x"], "EXA_API_KEY", "made-up")).toBe("made-up");
  });

  // An engine built in this repo is found beside the source, and really locks it.
  const built = locateBinary("regent-deacon", "NO_SUCH_SETTING").ok;
  test.skipIf(built)("stays as it was when no engine can lock the new key", () => {
    const path = join(home, ".env");
    writeFileSync(path, `${LOCKED_LINE}\n`);
    const prior = { path: process.env.PATH, deacon: process.env.REGENT_DEACON_PATH };
    // Any program that is not an engine: it answers nothing usable. And not from
    // the repo, where an engine that was built can really lock it.
    const from = process.cwd();
    process.chdir(home);
    process.env.PATH = "";
    process.env.REGENT_DEACON_PATH = process.execPath;
    try {
      expect(keysCommand("", ["set", "EXA_API_KEY", "--stdin"], () => "made-up-exa\n")).toBe(1);
    } finally {
      process.chdir(from);
      process.env.PATH = prior.path;
      if (prior.deacon === undefined) delete process.env.REGENT_DEACON_PATH;
      else process.env.REGENT_DEACON_PATH = prior.deacon;
    }
    expect(readFileSync(path, "utf8")).toBe(`${LOCKED_LINE}\n`);
    expect(said.join("\n")).not.toContain("made-up-exa");
  });

  test("doctor hears why a key can't be used, and nothing when it can", () => {
    const asked: unknown[] = [];
    const opens = (...args: unknown[]) => {
      asked.push(args);
      return {};
    };
    expect(whyLocked(home, "EXA_API_KEY", "enc:v1:AAAA", opens)).toBeUndefined();
    expect(asked).toEqual([[home, ["check", "EXA_API_KEY"], "enc:v1:AAAA"]]);
    const shut = () => {
      throw new Error("EXA_API_KEY is locked: this computer's key store can't be used");
    };
    expect(whyLocked(home, "EXA_API_KEY", "enc:v1:AAAA", shut)).toContain("key store");
  });

  test("never gives doctor the locked text as a key", () => {
    writeFileSync(join(home, ".env"), "LOCKTEST_API_KEY=enc:v1:AAAA\n");
    const info = { keyCandidates: ["LOCKTEST_API_KEY"] } as unknown as Parameters<
      typeof activeProviderKey
    >[1];
    const active = activeProviderKey(home, info);
    expect(active.value).toBeUndefined();
    expect(active.locked).toBe("LOCKTEST_API_KEY");
  });
});
