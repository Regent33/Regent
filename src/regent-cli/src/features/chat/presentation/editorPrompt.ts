// `/prompt`: write the next message in your own editor. $VISUAL, then $EDITOR,
// else Notepad on Windows and vi elsewhere. The editor runs synchronously, so
// Ink can't redraw under a terminal editor (which draws on the alternate
// screen and hands the chat back as it was); a GUI editor blocks until its
// window closes. Split from chatCommands (file-size rule).
import { spawnSync } from "node:child_process";
import { mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";

type Run = (
  command: string,
  options: { stdio: "inherit"; shell: true },
) => {
  status: number | null;
  error?: Error;
};

export function editorCommand(
  env: NodeJS.ProcessEnv = process.env,
  platform: NodeJS.Platform = process.platform,
): string {
  return env.VISUAL?.trim() || env.EDITOR?.trim() || (platform === "win32" ? "notepad" : "vi");
}

/** What was written, trimmed (`""` for nothing); `error` when the editor failed. */
export function writeInEditor(
  start = "",
  editor = editorCommand(),
  run: Run = spawnSync,
): { text: string; error?: string } {
  const dir = mkdtempSync(join(tmpdir(), "regent-prompt-"));
  const file = join(dir, "PROMPT.md");
  writeFileSync(file, start);
  try {
    // Quoted: the temp folder sits under the user's name, which can have spaces.
    const done = run(`${editor} "${file}"`, { stdio: "inherit", shell: true });
    if (done.error) return { text: "", error: done.error.message };
    if (done.status !== 0) return { text: "", error: `${editor} exited with ${done.status}` };
    return { text: readFileSync(file, "utf8").trim() };
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
}
