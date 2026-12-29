// `/image <path>` and `/paste`: a picture goes with the next message. The file
// is staged through the deacon (`attachment.put`) and the message carries its
// path, which Regent opens with its vision tool. Split from chatCommands
// (file-size rule).
import { readFile } from "node:fs/promises";
import { basename, extname, join, resolve } from "node:path";
import { readClipboardImage } from "@features/chat/data/clipboardImage.ts";

const PICTURES = new Set([".png", ".jpg", ".jpeg", ".gif", ".webp", ".bmp"]);
/** What the deacon accepts (`attachment_ops::MAX_ATTACHMENT_BYTES`). */
const MAX_BYTES = 20 * 1024 * 1024;

export interface AttachContext {
  readonly cwd: string;
  readonly home: string;
  readonly note: (text: string) => void;
  /** Stages a file for the next message; resolves to why it failed, if it did. */
  readonly attach: (name: string, base64: string) => Promise<string | undefined>;
}

async function stage(c: AttachContext, name: string, bytes: Buffer): Promise<void> {
  if (bytes.length > MAX_BYTES) return c.note(`⚠ ${name} is over 20 MB; attach a smaller copy`);
  const failed = await c.attach(name, bytes.toString("base64"));
  c.note(
    failed
      ? `⚠ couldn't attach ${name}: ${failed}`
      : `✓ attached ${name}; it goes with your next message`,
  );
}

/** `/image <path>`: a picture from disk, relative to the chat's folder. */
export async function attachImageFile(c: AttachContext, arg: string): Promise<void> {
  const typed = arg.trim().replace(/^(["'])(.*)\1$/, "$2");
  if (!typed) return c.note("usage: /image <path to a picture>");
  if (!PICTURES.has(extname(typed).toLowerCase())) {
    return c.note(`⚠ /image takes a picture: ${[...PICTURES].join(" ")}`);
  }
  const path = typed.startsWith("~") ? join(c.home, typed.slice(1)) : resolve(c.cwd, typed);
  const bytes = await readFile(path).catch(() => null);
  if (!bytes) return c.note(`⚠ no such file: ${path}`);
  await stage(c, basename(path), bytes);
}

/** `/paste`: the picture on the clipboard. */
export async function attachClipboard(
  c: AttachContext,
  read: () => Promise<Buffer | null> = readClipboardImage,
): Promise<void> {
  const png = await read();
  if (!png) return c.note("⚠ no picture on the clipboard; copy one first, or use /image <path>");
  await stage(c, `clipboard-${Date.now()}.png`, png);
}
