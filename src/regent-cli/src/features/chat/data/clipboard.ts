// Puts text on the system clipboard (`/copy`). The platform's own tool first;
// when there is none (a bare Linux box, an SSH session) the terminal is asked
// to do it with OSC 52, which most modern terminals honour.
import { spawn } from "node:child_process";
import { HELPER_FOLDER, program } from "@shared/infrastructure/helper.ts";

const TOOLS: Record<string, readonly (readonly string[])[]> = {
  win32: [
    [
      "powershell",
      "-NoProfile",
      "-Command",
      "[Console]::InputEncoding=[Text.UTF8Encoding]::new($false); Set-Clipboard -Value ([Console]::In.ReadToEnd())",
    ],
  ],
  darwin: [["pbcopy"]],
  linux: [["wl-copy"], ["xclip", "-selection", "clipboard"], ["xsel", "--clipboard", "--input"]],
};

function pipeTo(cmd: readonly string[], text: string): Promise<boolean> {
  return new Promise((done) => {
    const [bin, ...args] = cmd;
    if (!bin) return done(false);
    const child = spawn(program(bin), args, {
      cwd: HELPER_FOLDER,
      stdio: ["pipe", "ignore", "ignore"],
      windowsHide: true,
    });
    child.on("error", () => done(false));
    child.on("close", (code) => done(code === 0));
    child.stdin.end(text, "utf8");
  });
}

/** How it was copied, so the note can say if the terminal had to do it. */
export async function copyText(text: string): Promise<"clipboard" | "terminal"> {
  for (const cmd of TOOLS[process.platform] ?? []) {
    if (await pipeTo(cmd, text)) return "clipboard";
  }
  process.stdout.write(`\x1b]52;c;${Buffer.from(text, "utf8").toString("base64")}\x07`);
  return "terminal";
}
