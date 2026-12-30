import { afterAll, describe, expect, test } from "bun:test";
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { fileUrl, osc8 } from "@features/files/domain/hyperlink.ts";
import { inspectLocal, linkPaths, resolveLocal } from "./localPaths.ts";

const root = mkdtempSync(join(tmpdir(), "regent-links-"));
afterAll(() => rmSync(root, { recursive: true, force: true }));
const make = (rel: string) => {
  const file = join(root, rel);
  mkdirSync(join(file, ".."), { recursive: true });
  writeFileSync(file, "x");
  return file;
};
const pdf = make("out dir/plan.pdf");
const exe = make("bin/setup.exe");
const env = make(".regent/.env");
const find = (raw: string) => inspectLocal(raw, root, root, {});

describe("inspectLocal", () => {
  test("resolves relative and home paths, and says what may open", () => {
    expect(find("out dir/plan.pdf")).toEqual({ path: pdf, dir: false, opening: "open" });
    expect(find("~/bin/setup.exe")?.opening).toBe("program");
    expect(find(env)?.opening).toBe("sealed");
    expect(find(root)?.opening).toBe("folder");
    expect(find("out dir/missing.pdf")).toBeNull();
  });

  test("network paths are refused before any stat", () => {
    expect(resolveLocal("\\\\host\\share\\a.pdf", root, root)).toBeUndefined();
    expect(resolveLocal("//host/share/a.pdf", root, root)).toBeUndefined();
    // The part after ~ stays inside the home folder, whatever it begins with.
    const tricky = ["~/\\\\host\\share\\a.pdf", "~///host/share/a.pdf"];
    // Another computer to Windows; anywhere else `\host` is a plain name.
    if (process.platform === "win32") tricky.push("/\\host/share/a.pdf");
    for (const raw of tricky) {
      expect(resolveLocal(raw, root, root) ?? root).toStartWith(root);
    }
  });
});

describe("linkPaths (the TUI's OSC 8 output)", () => {
  test("an existing file becomes a file:// hyperlink on its own text", () => {
    const text = `Saved \`${pdf}\`.`;
    expect(linkPaths(text, false, true, find)).toBe(`Saved \`${osc8(fileUrl(pdf), pdf)}\`.`);
  });

  test("a program links to its folder, never to itself", () => {
    expect(linkPaths(exe, true, true, find)).toBe(osc8(fileUrl(join(root, "bin")), exe));
  });

  test("a missing path stays plain, and so does everything without OSC 8 support", () => {
    const missing = `see ${join(root, "nope.pdf")} now`;
    expect(linkPaths(missing, false, true, find)).toBe(missing);
    expect(linkPaths(`Saved ${pdf}`, false, false, find)).toBe(`Saved ${pdf}`);
  });
});
