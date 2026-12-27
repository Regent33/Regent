import { describe, expect, test } from "bun:test";
import { isLinkGesture, keepPathBackslashes, planActivation, relativeInside } from "./pathLinks";

const ev = (over: Partial<{ ctrlKey: boolean; metaKey: boolean }> = {}) => ({
  ctrlKey: false,
  metaKey: false,
  ...over,
});

describe("isLinkGesture", () => {
  test("Ctrl activates on Windows and Linux, a plain click never does", () => {
    expect(isLinkGesture(ev({ ctrlKey: true }), false)).toBe(true);
    expect(isLinkGesture(ev(), false)).toBe(false);
    expect(isLinkGesture(ev({ metaKey: true }), false)).toBe(false);
  });

  test("Cmd activates on macOS, Ctrl does not", () => {
    expect(isLinkGesture(ev({ metaKey: true }), true)).toBe(true);
    expect(isLinkGesture(ev({ ctrlKey: true }), true)).toBe(false);
  });
});

describe("relativeInside", () => {
  test("a file under the root, separators and case folded on Windows", () => {
    expect(relativeInside("C:\\Work\\Repo\\src\\a.ts", "c:/work/repo")).toBe("src/a.ts");
    expect(relativeInside("C:\\Work\\Repo\\src\\a.ts", "\\\\?\\C:\\Work\\Repo\\")).toBe("src/a.ts");
  });

  test("outside the root, a sibling with the same prefix, or the root itself", () => {
    expect(relativeInside("C:\\Work\\Other\\a.ts", "C:\\Work\\Repo")).toBeUndefined();
    expect(relativeInside("C:\\Work\\Repo2\\a.ts", "C:\\Work\\Repo")).toBeUndefined();
    expect(relativeInside("C:\\Work\\Repo", "C:\\Work\\Repo")).toBeUndefined();
  });

  test("POSIX paths stay case-sensitive", () => {
    expect(relativeInside("/home/me/repo/a.md", "/home/me/repo")).toBe("a.md");
    expect(relativeInside("/home/me/Repo/a.md", "/home/me/repo")).toBeUndefined();
  });
});

describe("planActivation", () => {
  test("inside the explorer's folder: the explorer shows it, no OS window", () => {
    expect(planActivation("C:\\w\\out\\a.pdf", "C:\\w")).toEqual({ rel: "out/a.pdf", osReveal: false });
  });

  test("outside it, or with no explorer open: the OS file manager reveals it", () => {
    expect(planActivation("C:\\Users\\me\\.regent\\artifacts\\a.pdf", "C:\\w")).toEqual({
      osReveal: true,
    });
    expect(planActivation("C:\\w\\a.pdf", undefined)).toEqual({ osReveal: true });
  });
});

describe("keepPathBackslashes", () => {
  test("a Windows path in prose keeps the backslash Markdown would eat", () => {
    expect(keepPathBackslashes("Saved C:\\Users\\Sam Rivera\\.regent\\a.pdf.")).toBe(
      "Saved C:\\Users\\Sam Rivera\\\\.regent\\a.pdf.",
    );
  });

  test("code spans, fenced blocks and already-escaped paths are left alone", () => {
    const code = "`C:\\x\\.env` and\n```\nC:\\y\\.git\n```\nand C:\\\\done\\\\.x";
    expect(keepPathBackslashes(code)).toBe(code);
  });
});
