import { describe, expect, test } from "bun:test";
import { fileUrl, hyperlinksSupported, osc8 } from "./hyperlink.ts";

describe("fileUrl", () => {
  test("a Windows path becomes file:///C:/… with each segment percent-encoded", () => {
    expect(fileUrl("C:\\Users\\Sam Rivera\\.regent\\a#1 (v2).pdf")).toBe(
      "file:///C:/Users/Sam%20Rivera/.regent/a%231%20(v2).pdf",
    );
  });

  test("a POSIX path keeps its leading slash", () => {
    expect(fileUrl("/home/me/my notes/ü.md")).toBe("file:///home/me/my%20notes/%C3%BC.md");
  });
});

test("osc8 wraps the text in a hyperlink the terminal can Ctrl+click", () => {
  expect(osc8("file:///C:/a.pdf", "C:\\a.pdf")).toBe(
    "\u001b]8;;file:///C:/a.pdf\u001b\\C:\\a.pdf\u001b]8;;\u001b\\",
  );
});

describe("hyperlinksSupported", () => {
  test("Windows Terminal and the terminals that speak OSC 8", () => {
    expect(hyperlinksSupported({ WT_SESSION: "x" }, true)).toBe(true);
    for (const program of ["vscode", "iTerm.app", "WezTerm", "ghostty"]) {
      expect(hyperlinksSupported({ TERM_PROGRAM: program }, true)).toBe(true);
    }
    expect(hyperlinksSupported({ TERM: "xterm-kitty" }, true)).toBe(true);
    expect(hyperlinksSupported({ VTE_VERSION: "7200" }, true)).toBe(true);
  });

  test("plain text elsewhere: an unknown terminal, a pipe, CI, a dumb TERM", () => {
    expect(hyperlinksSupported({}, true)).toBe(false);
    expect(hyperlinksSupported({ TERM_PROGRAM: "Apple_Terminal" }, true)).toBe(false);
    expect(hyperlinksSupported({ WT_SESSION: "x" }, false)).toBe(false);
    expect(hyperlinksSupported({ WT_SESSION: "x", CI: "true" }, true)).toBe(false);
    expect(hyperlinksSupported({ VTE_VERSION: "4200" }, true)).toBe(false);
  });

  test("FORCE_HYPERLINK overrides the guess either way", () => {
    expect(hyperlinksSupported({ FORCE_HYPERLINK: "1" }, false)).toBe(true);
    expect(hyperlinksSupported({ FORCE_HYPERLINK: "0", WT_SESSION: "x" }, true)).toBe(false);
  });
});
