// `regent open <path>` (and `/open` in chat): open a file with its default
// app and show it in its folder. Same rules as a chat link: a program,
// script, folder or sealed Regent file is only shown, never opened.
import { spawn } from "node:child_process";
import { homedir } from "node:os";
import { dirname } from "node:path";
import { EXIT } from "@app/cli/exit.ts";
import { out, printError } from "@app/cli/runtime.ts";
import { inspectLocal } from "@features/files/data/localPaths.ts";
import type { Opening } from "@features/files/domain/pathSafety.ts";
import { HELPER_FOLDER, program } from "@shared/infrastructure/helper.ts";

export interface Launch {
  readonly command: string;
  readonly args: readonly string[];
  /** Windows only: pass args as written (explorer's `/select,"…"` needs it). */
  readonly verbatim: boolean;
}

/** How to open and/or reveal `path` on this platform. Paths are absolute, so
 * none can be read as an option; Windows forbids `"` in paths, so the quoting
 * cannot be broken out of. */
export function openSteps(path: string, kind: Opening, platform: NodeJS.Platform): Launch[] {
  const opens = kind === "open";
  if (platform === "win32") {
    const reveal = { command: "explorer.exe", args: [`/select,"${path}"`], verbatim: true };
    return opens
      ? [{ command: "explorer.exe", args: [`"${path}"`], verbatim: true }, reveal]
      : [reveal];
  }
  if (platform === "darwin") {
    const reveal = { command: "open", args: ["-R", path], verbatim: false };
    return opens ? [{ command: "open", args: [path], verbatim: false }, reveal] : [reveal];
  }
  // No standard "select this file" on Linux: open the folder that holds it.
  const reveal = { command: "xdg-open", args: [dirname(path)], verbatim: false };
  return opens ? [{ command: "xdg-open", args: [path], verbatim: false }, reveal] : [reveal];
}

const WHY: Record<Exclude<Opening, "open">, string> = {
  folder: "it is a folder",
  program: "it is a program or script, which Regent never runs from a link",
  sealed: "it is Regent's own settings, keys or state",
};

function launchDetached(step: Launch): void {
  const child = spawn(program(step.command), [...step.args], {
    cwd: HELPER_FOLDER,
    detached: true,
    stdio: "ignore",
    windowsVerbatimArguments: step.verbatim,
  });
  child.on("error", (e) => printError(`${step.command}: ${e.message}`));
  child.unref();
}

interface OpenDeps {
  readonly launch: (step: Launch) => void;
  readonly say: (line: string) => void;
  readonly cwd: string;
  readonly home: string;
  readonly env: NodeJS.ProcessEnv;
}

export function openCommand(args: readonly string[], deps?: Partial<OpenDeps>): number {
  const { launch, say, cwd, home, env }: OpenDeps = {
    launch: launchDetached,
    say: out,
    cwd: process.cwd(),
    home: homedir(),
    env: process.env,
    ...deps,
  };
  // Rejoined, so an unquoted path with spaces still works.
  const raw = args.join(" ").trim();
  if (raw === "") {
    printError("usage: regent open <path>");
    return EXIT.usage;
  }
  const found = inspectLocal(raw, cwd, home, env);
  if (found === null) {
    printError(`no such file or folder here: ${raw}`);
    return EXIT.failure;
  }
  for (const step of openSteps(found.path, found.opening, process.platform)) launch(step);
  say(
    found.opening === "open"
      ? `opened ${found.path}, and showed it in its folder`
      : `showed ${found.path} in its folder (not opened: ${WHY[found.opening]})`,
  );
  return EXIT.ok;
}
