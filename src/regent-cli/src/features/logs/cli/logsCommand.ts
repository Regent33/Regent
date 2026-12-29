// `regent logs [-f] [--all] [--search <words>] [--level warn|error] [--safety]
// [--cli]`: the newest lines of the engine's newest log file, made readable.
// `--safety`: who allowed and changed what. `--cli`: what stopped this program. Into a pipe or a file
// goes the whole log (or what was searched for) as it is.
import {
  closeSync,
  existsSync,
  openSync,
  readdirSync,
  readFileSync,
  readSync,
  statSync,
} from "node:fs";
import { join } from "node:path";
import { parseFlags } from "@app/cli/args.ts";
import { out, printError } from "@app/cli/runtime.ts";
import { regentHome } from "@shared/infrastructure/deacon/locate.ts";
import { style } from "@shared/ui/style.ts";

const NEWEST = 40;
/** The name the engine gives those lines (regent-tools, domain/noted.rs). */
const SAFETY = "regent::safety";
const LEVELS: Record<string, (s: string) => string> = { WARN: style.warn, ERROR: style.fail };

/** `2026-12-25T20:30:01.85+08:00  INFO some::module: text` as `20:30:01 text`. */
export function readable(line: string): string {
  const parts = /^\d{4}-\d\d-\d\dT(\d\d:\d\d:\d\d)\S*\s+(\w+)\s+[\w:{}= ]*?[\w}]: (.*)$/.exec(line);
  if (!parts) return line;
  const [, time = "", level = "", text = ""] = parts;
  return `${style.grey(time)}  ${(LEVELS[level] ?? style.grey)(level.toLowerCase().padEnd(5))}  ${text}`;
}

/** Whether a line is wanted: as bad as `level` at least, with `words` in it. */
export function wanted(line: string, words = "", level = ""): boolean {
  const bad = level === "error" ? / ERROR / : level === "warn" ? / (ERROR|WARN) / : undefined;
  return (!bad || bad.test(line)) && line.toLowerCase().includes(words.toLowerCase());
}

export async function logsCommand(profile: string, args: string[]): Promise<number> {
  const { values } = parseFlags(args, {
    follow: { type: "boolean", alias: "f" },
    all: { type: "boolean" },
    search: { type: "string" },
    level: { type: "string" },
    safety: { type: "boolean" },
    cli: { type: "boolean" },
  });
  const word = (v: unknown) => (typeof v === "string" ? v : "");
  const [words, level] = [word(values.search), word(values.level)];
  if (!["", "warn", "error"].includes(level)) {
    printError("--level is warn or error");
    return 1;
  }
  const keep = (line: string) =>
    wanted(line, words, level) && (!values.safety || line.includes(SAFETY));
  const narrowed = words !== "" || level !== "" || values.safety === true;
  const dir = join(regentHome(profile), "logs");
  const noLogs = `no log files in ${dir} (has Regent run yet?)`;

  if (!existsSync(dir)) {
    printError(noLogs);
    return 1;
  }
  const latest = readdirSync(dir)
    .filter((f) => (values.cli ? f === "cli.log" : f.startsWith("regent.log")))
    .sort()
    .at(-1);
  if (!latest) {
    printError(noLogs);
    return 1;
  }

  const path = join(dir, latest);
  const whole = readFileSync(path, "utf8");
  const text = narrowed ? whole.split("\n").filter(keep).join("\n") : whole;
  if (process.stdout.isTTY) {
    if (text.trim() === "") out(style.grey("Nothing in the newest log matches."));
    const lines = text.trim() === "" ? [] : text.trimEnd().split("\n");
    const shown = values.all ? lines : lines.slice(-NEWEST);
    if (shown.length < lines.length) {
      out(
        style.grey(`The newest ${NEWEST} of ${lines.length} lines. All of them: regent logs --all`),
      );
    }
    for (const line of shown) out(readable(line));
    out(style.grey(path));
  } else process.stdout.write(text);
  if (!values.follow) return 0;
  return await follow(path, keep);
}

// Poll for appended bytes (newest rolling file) until Ctrl-C.
function follow(path: string, keep: (line: string) => boolean): Promise<number> {
  return new Promise((resolve) => {
    let pos = statSync(path).size;
    const id = setInterval(() => {
      const size = statSync(path).size;
      if (size <= pos) return;
      const fd = openSync(path, "r");
      const buf = Buffer.alloc(size - pos);
      readSync(fd, buf, 0, buf.length, pos);
      closeSync(fd);
      // Whole lines only; the rest of one comes with the next look.
      const whole = buf.lastIndexOf("\n") + 1;
      if (whole === 0) return;
      pos += whole;
      const lines = buf.subarray(0, whole).toString("utf8").trimEnd().split("\n").filter(keep);
      for (const line of lines) out(process.stdout.isTTY ? readable(line) : line);
    }, 500);
    process.on("SIGINT", () => {
      clearInterval(id);
      resolve(0);
    });
  });
}
