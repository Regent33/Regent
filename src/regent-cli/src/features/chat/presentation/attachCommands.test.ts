import { describe, expect, test } from "bun:test";
import { mkdtempSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { fromAppleScript } from "@features/chat/data/clipboardImage.ts";
import {
  type AttachContext,
  attachClipboard,
  attachImageFile,
} from "@features/chat/presentation/attachCommands.ts";

const PNG = Buffer.from([0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a]);

function context(cwd: string, failWith?: string) {
  const notes: string[] = [];
  const staged: Array<[string, string]> = [];
  const c: AttachContext = {
    cwd,
    home: cwd,
    note: (t) => notes.push(t),
    attach: async (name, base64) => {
      staged.push([name, base64]);
      return failWith;
    },
  };
  return { c, notes, staged };
}

describe("/image", () => {
  const dir = mkdtempSync(join(tmpdir(), "regent-image-"));
  writeFileSync(join(dir, "shot.png"), PNG);

  test("stages a picture from the chat's folder", async () => {
    const { c, notes, staged } = context(dir);
    await attachImageFile(c, '"shot.png"');
    expect(staged).toEqual([["shot.png", PNG.toString("base64")]]);
    expect(notes).toEqual(["✓ attached shot.png; it goes with your next message"]);
  });

  test("refuses what isn't a picture or isn't there, staging nothing", async () => {
    const { c, notes, staged } = context(dir);
    await attachImageFile(c, "notes.txt");
    await attachImageFile(c, "gone.png");
    await attachImageFile(c, "");
    expect(staged).toEqual([]);
    expect(notes[0]).toContain("/image takes a picture");
    expect(notes[1]).toContain("no such file");
    expect(notes[2]).toBe("usage: /image <path to a picture>");
  });

  test("says why when the deacon refuses it", async () => {
    const { c, notes } = context(dir, "attachment exceeds limit");
    await attachImageFile(c, "shot.png");
    expect(notes).toEqual(["⚠ couldn't attach shot.png: attachment exceeds limit"]);
  });
});

describe("/paste", () => {
  test("stages the clipboard's picture, or says there is none", async () => {
    const { c, notes, staged } = context(tmpdir());
    await attachClipboard(c, async () => null);
    await attachClipboard(c, async () => PNG);
    expect(notes[0]).toContain("no picture on the clipboard");
    expect(staged).toHaveLength(1);
    expect(staged[0]?.[0]).toMatch(/^clipboard-\d+\.png$/);
  });

  test("reads osascript's dump of a PNG", () => {
    expect(fromAppleScript("«data PNGf89504E47»")).toEqual(PNG.subarray(0, 4));
    expect(fromAppleScript("some text")).toBeNull();
  });
});
