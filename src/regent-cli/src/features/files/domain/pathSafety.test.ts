import { describe, expect, test } from "bun:test";
import { opening, RUNS, runsWhenOpened, sealed } from "./pathSafety.ts";

describe("runsWhenOpened", () => {
  test("programs, scripts and shortcuts run; documents do not", () => {
    for (const name of ["a.exe", "b.MSI", "c.bat", "d.cmd", "e.ps1", "f.vbs", "g.js", "h.lnk"]) {
      expect(runsWhenOpened(`C:\\x\\${name}`, {})).toBe(true);
    }
    for (const name of ["a.url", "b.reg", "c.jar", "d.hta", "e.appref-ms", "f.scr", "g.cpl"]) {
      expect(runsWhenOpened(`C:\\x\\${name}`, {})).toBe(true);
    }
    expect(runsWhenOpened("C:\\x\\plan.pdf", {})).toBe(false);
    expect(runsWhenOpened("/home/me/notes", {})).toBe(false);
  });

  test("Windows PATHEXT and a Unix executable bit count too", () => {
    expect(runsWhenOpened("C:\\x\\tool.foo", { pathext: ".COM;.EXE;.FOO" })).toBe(true);
    expect(runsWhenOpened("/usr/local/bin/tool", { executableBit: true })).toBe(true);
  });
});

describe("sealed", () => {
  test("a Regent home is sealed outside artifacts, attachments and logs", () => {
    expect(sealed("C:\\Users\\me\\.regent\\.env")).toBe(true);
    expect(sealed("C:\\Users\\me\\.regent\\state.db")).toBe(true);
    expect(sealed("/home/me/.regent/keys/a.key")).toBe(true);
    expect(sealed("C:\\Users\\me\\.regent\\artifacts\\report\\plan.pdf")).toBe(false);
    expect(sealed("/home/me/.regent/logs/regent.log")).toBe(false);
    expect(sealed("C:\\work\\repo\\config.yaml")).toBe(false);
  });

  test("profiles and a custom REGENT_HOME are homes; the outermost one decides", () => {
    expect(sealed("/home/me/.regent-profiles/work/config.yaml")).toBe(true);
    expect(sealed("D:\\RH\\state.db", "d:/rh")).toBe(true);
    expect(sealed("D:\\RH\\attachments\\a.png", "D:\\RH")).toBe(false);
    expect(sealed("/home/me/.regent/artifacts/p/.regent/x.md")).toBe(false);
  });
});

describe("opening", () => {
  test("only a plain document opens; everything else is revealed, with why", () => {
    expect(opening("C:\\x\\plan.pdf", { dir: false })).toBe("open");
    expect(opening("C:\\x", { dir: true })).toBe("folder");
    expect(opening("C:\\x\\setup.exe", { dir: false })).toBe("program");
    expect(opening("C:\\Users\\me\\.regent\\.env", { dir: false })).toBe("sealed");
  });
});

test("the App and the terminal keep the same programs from opening", async () => {
  const app = new URL(
    "../../../../../regent-app/Desktop/src-tauri/src/chat_paths/safety.rs",
    import.meta.url,
  );
  const list = (await Bun.file(app).text()).split("const RUNS: &[&str] = &[")[1]?.split("];")[0];
  const names = [...(list ?? "").matchAll(/"([^"]+)"/g)].map((m) => m[1] as string);
  expect(names.length).toBeGreaterThan(100);
  expect([...RUNS].sort()).toEqual([...new Set(names)].sort());
});
