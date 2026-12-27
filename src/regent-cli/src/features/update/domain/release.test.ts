import { describe, expect, test } from "bun:test";
import { compareVersions, platformKey, readRelease } from "./release.ts";

const HASH = "ab".repeat(32);
const asset = { name: "regent-windows-x86_64.zip", sha256: HASH, size: 1234 };
// The first manifests had only this much.
const old = (extra = {}, version = "0.3.0", schema = 1) => ({
  schema,
  channels: {
    stable: {
      version,
      components: { core: { assets: { "windows-x86_64": { ...asset, ...extra } } } },
    },
  },
});
const read = (value: unknown, key = "windows-x86_64") => readRelease(JSON.stringify(value), key);

describe("readRelease", () => {
  test("reads an old manifest that has only a version and the files", () => {
    expect(read(old())).toEqual({ version: "0.3.0", ...asset, signed: false });
  });

  test("ignores fields and parts it doesn't know", () => {
    const manifest = old({ mirror: "https://evil.example/regent.zip" });
    const next = {
      ...manifest,
      signing_key_id: "regent-2027a",
      wormhole: { depth: 3 },
      channels: { ...manifest.channels, nightly: null },
    };
    expect(read(next)).toEqual({ version: "0.3.0", ...asset, signed: true });
  });

  test("refuses a file name that isn't the official one for this computer", () => {
    for (const name of [
      "regent-linux-x86_64.tar.gz",
      "../regent-windows-x86_64.zip",
      "x",
      "",
      null,
    ]) {
      expect(() => read(old({ name }))).toThrow("not the official name");
    }
  });

  test("says so when the release has nothing for this computer", () => {
    expect(() => read(old(), "macos-x86_64")).toThrow("macos-x86_64");
    expect(() => read(old(), "constructor")).toThrow("constructor");
  });

  test("refuses a damaged or foreign manifest", () => {
    expect(() => readRelease("<html>", "windows-x86_64")).toThrow();
    expect(() => readRelease(" ".repeat(200_000), "windows-x86_64")).toThrow("too large");
    for (const bad of [null, [], {}, old({}, "0.3"), old({}, "../0.3.0"), old({}, "0.3.0", 2)]) {
      expect(() => read(bad)).toThrow();
    }
    for (const bad of [
      { sha256: "abc" },
      { sha256: 5 },
      { size: -1 },
      { size: 2 ** 40 },
      { size: "9" },
    ]) {
      expect(() => read(old(bad))).toThrow("size or checksum");
    }
  });
});

test("versions compare as numbers", () => {
  expect(compareVersions("0.10.0", "0.9.9")).toBeGreaterThan(0);
  expect(compareVersions("0.2.0", "0.2.0")).toBe(0);
  expect(compareVersions("0.2.0", "1.0.0")).toBeLessThan(0);
});

test("the platform is named as the release files are", () => {
  expect(platformKey("win32", "x64")).toBe("windows-x86_64");
  expect(platformKey("darwin", "arm64")).toBe("macos-aarch64");
  expect(platformKey("linux", "x64")).toBe("linux-x86_64");
  expect(() => platformKey("freebsd", "x64")).toThrow();
});
