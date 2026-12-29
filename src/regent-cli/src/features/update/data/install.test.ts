import { afterAll, describe, expect, test } from "bun:test";
import {
  copyFileSync,
  linkSync,
  mkdirSync,
  readdirSync,
  readFileSync,
  readlinkSync,
  symlinkSync,
  writeFileSync,
} from "node:fs";
import { join } from "node:path";
import { findInstall, history, type Install, switchTo, takeLock } from "./install.ts";
import { cleanUp, put, temp } from "./updateHarness.ts";

afterAll(cleanUp);

const WINDOWS = process.platform === "win32";
const CLI = WINDOWS ? "regent-cli.exe" : "regent-cli";
const SOURCE = JSON.stringify(join(import.meta.dir, "install.ts"));

/** This Bun under another name, so the launcher starts a real program. */
function program(dir: string): string {
  mkdirSync(dir, { recursive: true });
  const path = join(dir, CLI);
  try {
    linkSync(process.execPath, path);
  } catch {
    copyFileSync(process.execPath, path); // another drive
  }
  return path;
}

// The installer writes the full path here; %~dp0 names the same folder.
const oldShim = '@echo off\r\n"%~dp0regent-cli.exe" %*\r\n';

/** What the one-line installer leaves behind, in a folder with a difficult name. */
function installed(): Install {
  const home = join(temp(), "Régent 漢字 it's & co");
  const root = join(home, ".regent");
  const exe = program(join(root, "bin"));
  const linkDir = join(home, "links");
  mkdirSync(linkDir);
  if (WINDOWS) writeFileSync(join(root, "bin", "regent.cmd"), oldShim);
  else symlinkSync(exe, join(linkDir, "regent"));
  return findInstall({ exe, roots: [root], linkDir });
}

const script = put(
  temp(),
  "say.ts",
  "console.log(JSON.stringify([process.execPath, ...process.argv.slice(2)])); process.exit(7);",
);

const inCmd = (path: string) => ["cmd.exe", "/d", "/c", "call", path];

function start(place: Install, args: string[] = [script]) {
  const command = WINDOWS ? inCmd(place.launcher) : [place.publicLink];
  const r = Bun.spawnSync([...command, ...args]);
  const out = r.stdout.toString().trim();
  return { code: r.exitCode, err: r.stderr.toString(), ran: out ? JSON.parse(out) : [] };
}

describe("the launcher", () => {
  test("starts the version that was switched to, with its arguments and exit code", () => {
    const place = installed();
    expect(history(place)).toEqual(["bin"]);
    expect(start(place).ran[0]).toBe(join(place.bin, CLI));

    program(join(place.versions, "0.3.0"));
    switchTo(place, ["0.3.0", "bin"]);
    expect(history(place)).toEqual(["0.3.0", "bin"]);
    const run = start(place, [script, "ask", "two words", "a=b"]);
    expect(run.ran).toEqual([join(place.versions, "0.3.0", CLI), "ask", "two words", "a=b"]);
    expect(run.code).toBe(7);
    expect(run.err).toBe("");

    switchTo(place, ["bin"]);
    expect(start(place).ran[0]).toBe(join(place.bin, CLI));
  }, 60_000);

  test("falls back to the first copy when the pointer is damaged or its folder is gone", () => {
    const place = installed();
    program(join(place.versions, "0.3.0"));
    switchTo(place, ["0.3.0", "bin"]);
    for (const bad of ["..\\..\\evil\n", "0.3.0 & echo hacked\n", "\n", ""]) {
      writeFileSync(join(place.versions, "current"), bad);
      expect(start(place).ran[0]).toBe(join(place.bin, CLI));
      expect(history(place)).toEqual(["bin"]);
    }
    switchTo(place, ["9.9.9", "bin"]);
    const run = start(place);
    expect(run.ran[0]).toBe(join(place.bin, CLI));
    expect(run.err).toContain("9.9.9");
  }, 60_000);

  test("reinstalling with the one-line installer wins over an older pointer", () => {
    const place = installed();
    program(join(place.versions, "0.3.0"));
    switchTo(place, ["0.3.0", "bin"]);
    if (WINDOWS) writeFileSync(place.launcher, oldShim);
    else Bun.spawnSync(["ln", "-sf", join(place.bin, CLI), place.publicLink]);
    expect(history(place)).toEqual(["bin"]);
    expect(start(place).ran[0]).toBe(join(place.bin, CLI));
  }, 60_000);

  test.skipIf(!WINDOWS)(
    "can replace the old regent.cmd while that file is running",
    () => {
      const place = installed();
      program(join(place.versions, "0.3.0"));
      const swap = put(
        temp(),
        "swap.ts",
        `import { switchTo } from ${SOURCE};
         switchTo(${JSON.stringify(place)}, ["0.3.0", "bin"]);
         console.log(JSON.stringify(["swapped"])); process.exit(5);`,
      );
      // cmd.exe goes on reading the replaced file where it stopped in the old one.
      expect(start(place, [swap])).toEqual({ code: 5, err: "", ran: ["swapped"] });
      expect(start(place).ran[0]).toBe(join(place.versions, "0.3.0", CLI));
    },
    60_000,
  );

  test.skipIf(!WINDOWS)(
    "finds its folder by name, in quotes, from another folder, and PowerShell sees the exit code",
    () => {
      const place = installed();
      const version = join(place.versions, "0.3.0");
      program(version);
      switchTo(place, ["0.3.0", "bin"]);
      const caller = put(
        temp(),
        "caller.cmd",
        `@chcp 65001 >nul\r\n@set "PATH=${place.bin};%PATH%"\r\n@"regent" "${script}"\r\n`,
      );
      const run = Bun.spawnSync(["cmd.exe", "/d", "/c", caller], { cwd: temp() });
      expect(run.stderr.toString()).toBe("");
      expect(JSON.parse(run.stdout.toString())[0]).toBe(join(version, CLI));
      expect(run.exitCode).toBe(7);

      const path = place.launcher.replaceAll("'", "''");
      const shell = ["powershell.exe", "-NoProfile", "-Command"];
      const viaShell = Bun.spawnSync([...shell, `& '${path}' '${script}'; exit $LASTEXITCODE`]);
      expect(viaShell.exitCode).toBe(7);
    },
    60_000,
  );

  test.skipIf(WINDOWS)("leaves a regent link that belongs to another copy alone", () => {
    const place = installed();
    program(join(place.versions, "0.3.0"));
    Bun.spawnSync(["ln", "-sf", "/bin/sh", place.publicLink]);
    switchTo(place, ["0.3.0", "bin"]);
    expect(readlinkSync(place.publicLink)).toBe("/bin/sh");
  });
});

describe("switchTo", () => {
  test("a switch that can't finish leaves the version that was active", () => {
    const place = installed();
    program(join(place.versions, "0.3.0"));
    // The launcher has to go into a folder that isn't there: the last step fails.
    const blocked = { ...place, launcher: join(temp(), "missing", "regent.cmd") };
    expect(() => switchTo(blocked, ["0.3.0", "bin"])).toThrow();
    expect(history(place)).toEqual(["bin"]);
    expect(start(place).ran[0]).toBe(join(place.bin, CLI));

    switchTo(place, ["0.3.0", "bin"]);
    // Killed after writing the new pointer beside the old one, before the rename.
    writeFileSync(join(place.versions, "current.123.tmp"), "0.4.0\n");
    expect(history(place)).toEqual(["0.3.0", "bin"]);
    expect(start(place).ran[0]).toBe(join(place.versions, "0.3.0", CLI));
    expect(readdirSync(place.bin).filter((n) => n.endsWith(".tmp"))).toEqual([]);
  }, 60_000);
});

describe("findInstall", () => {
  const root = temp();
  const exe = put(join(root, "bin"), CLI, "x");
  const linkDir = temp();

  test("knows the one-line installation and a version folder", () => {
    expect(findInstall({ exe, roots: [temp(), root], linkDir }).root).toBe(root);
    const newer = put(join(root, "versions", "0.3.0"), CLI, "x");
    expect(findInstall({ exe: newer, roots: [root], linkDir }).root).toBe(root);
  });

  test("says why any other copy can't be updated here", () => {
    const setup = put(join(temp(), "Programs", "Regent", "bin"), CLI, "x");
    expect(() => findInstall({ exe: setup, roots: [root], linkDir })).toThrow(setup);
    const pin = join(root, "bin", "regent-deacon.exe");
    expect(() => findInstall({ exe, roots: [root], linkDir, pin })).toThrow(pin);
    expect(() => findInstall({ exe: process.execPath, roots: [root], linkDir })).toThrow("source");
  });
});

describe("takeLock", () => {
  test("lets one update run at a time, and a killed one doesn't block the next", async () => {
    const versions = join(temp(), "versions");
    const release = takeLock(versions);
    expect(() => takeLock(versions)).toThrow("another update");
    release();
    takeLock(versions)();

    const holder = put(
      temp(),
      "hold.ts",
      `import { takeLock } from ${SOURCE};
       // Kept, as an update keeps it: Bun closes a database that nobody holds.
       globalThis.kept = takeLock(${JSON.stringify(versions)});
       console.log("held"); setInterval(() => {}, 1000);`,
    );
    const child = Bun.spawn([process.execPath, holder], { stdout: "pipe", stderr: "pipe" });
    const { value } = await child.stdout.getReader().read();
    // Without the word it has died, and says why.
    const said = value ? new TextDecoder().decode(value) : await new Response(child.stderr).text();
    expect(said.trim()).toBe("held");
    expect(() => takeLock(versions)).toThrow("another update");
    child.kill(9);
    await child.exited;
    takeLock(versions)();
    expect(readFileSync(join(versions, "update.lock")).length).toBe(0);
  }, 30_000);
});
