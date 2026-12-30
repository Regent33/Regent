// Reads a picture off the system clipboard as PNG bytes (`/paste`). The
// platform's own tool, the same way `/copy` writes text; null when there is
// none, or when the clipboard holds no image.
import { spawn } from "node:child_process";
import { HELPER_FOLDER, program } from "@shared/infrastructure/helper.ts";

const WINDOWS_PNG =
  "Add-Type -AssemblyName System.Windows.Forms; $i = [Windows.Forms.Clipboard]::GetImage(); " +
  "if ($i) { $m = New-Object IO.MemoryStream; $i.Save($m, [Drawing.Imaging.ImageFormat]::Png); " +
  "[Convert]::ToBase64String($m.ToArray()) }";

interface Reader {
  readonly cmd: readonly string[];
  readonly decode: (out: Buffer) => Buffer | null;
}

const fromBase64 = (out: Buffer) => {
  const text = out.toString("utf8").trim();
  return text ? Buffer.from(text, "base64") : null;
};
const asIs = (out: Buffer) => (out.length > 0 ? out : null);

/** osascript prints the clipboard's PNG as `«data PNGf89504E47…»`. */
export function fromAppleScript(out: string): Buffer | null {
  const hex = /«data PNGf([0-9A-Fa-f]+)»/.exec(out)?.[1];
  return hex ? Buffer.from(hex, "hex") : null;
}

const READERS: Record<string, readonly Reader[]> = {
  win32: [
    { cmd: ["powershell", "-NoProfile", "-STA", "-Command", WINDOWS_PNG], decode: fromBase64 },
  ],
  darwin: [
    {
      cmd: ["osascript", "-e", "the clipboard as «class PNGf»"],
      decode: (out) => fromAppleScript(out.toString("utf8")),
    },
  ],
  linux: [
    { cmd: ["wl-paste", "--no-newline", "--type", "image/png"], decode: asIs },
    { cmd: ["xclip", "-selection", "clipboard", "-t", "image/png", "-o"], decode: asIs },
  ],
};

const PNG_MAGIC = Buffer.from([0x89, 0x50, 0x4e, 0x47]);

function stdoutOf(cmd: readonly string[]): Promise<Buffer | null> {
  return new Promise((done) => {
    const [bin, ...args] = cmd;
    if (!bin) return done(null);
    const chunks: Buffer[] = [];
    const child = spawn(program(bin), args, {
      cwd: HELPER_FOLDER,
      stdio: ["ignore", "pipe", "ignore"],
      windowsHide: true,
    });
    const timer = setTimeout(() => child.kill(), 10_000);
    child.stdout.on("data", (chunk: Buffer) => chunks.push(chunk));
    child.on("error", () => done(null));
    child.on("close", (code) => {
      clearTimeout(timer);
      done(code === 0 ? Buffer.concat(chunks) : null);
    });
  });
}

export async function readClipboardImage(): Promise<Buffer | null> {
  for (const reader of READERS[process.platform] ?? []) {
    const out = await stdoutOf(reader.cmd);
    const png = out ? reader.decode(out) : null;
    if (png?.subarray(0, 4).equals(PNG_MAGIC)) return png;
  }
  return null;
}
