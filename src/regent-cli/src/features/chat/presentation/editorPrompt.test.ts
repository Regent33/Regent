import { describe, expect, test } from "bun:test";
import { readFileSync, writeFileSync } from "node:fs";
import { editorCommand, writeInEditor } from "@features/chat/presentation/editorPrompt.ts";

/** A stand-in editor: sees what the file starts with, then writes `typed`. */
function editor(typed: string, seen: string[] = [], status = 0) {
  return (command: string) => {
    const file = /"([^"]+)"$/.exec(command)?.[1] ?? "";
    seen.push(readFileSync(file, "utf8"));
    writeFileSync(file, typed);
    return { status };
  };
}

describe("/prompt", () => {
  test("sends what was written in the editor, starting from the typed text", () => {
    const seen: string[] = [];
    expect(writeInEditor("draft", "ed", editor("  the full message\n", seen))).toEqual({
      text: "the full message",
    });
    expect(seen).toEqual(["draft"]);
  });

  test("an editor that fails sends nothing and says why", () => {
    expect(writeInEditor("", "ed", editor("ignored", [], 1))).toEqual({
      text: "",
      error: "ed exited with 1",
    });
    const missing = () => ({ status: null, error: new Error("spawn ed ENOENT") });
    expect(writeInEditor("", "ed", missing).error).toBe("spawn ed ENOENT");
  });

  test("VISUAL, then EDITOR, then the platform's own", () => {
    expect(editorCommand({ VISUAL: "code --wait", EDITOR: "vim" }, "linux")).toBe("code --wait");
    expect(editorCommand({ EDITOR: "nano" }, "linux")).toBe("nano");
    expect(editorCommand({}, "win32")).toBe("notepad");
    expect(editorCommand({ EDITOR: " " }, "darwin")).toBe("vi");
  });
});
