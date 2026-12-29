// A mistake in config.yaml keeps the engine from starting, and its own words
// for that ("fatal: yaml: …") name neither the file nor what to do.
import { readFileSync } from "node:fs";
import { join } from "node:path";

/** The line a setting is on, when the engine only gives its name. */
function lineOf(file: string, field: string | undefined): string | undefined {
  if (!field) return undefined;
  try {
    const lines = readFileSync(file, "utf8").split("\n");
    const at = lines.findIndex((line) => line.trimStart().startsWith(`${field}:`));
    return at < 0 ? undefined : String(at + 1);
  } catch {
    return undefined;
  }
}

/** What is wrong with config.yaml, if that is why the engine stopped. */
export function brokenSettings(home: string, said: string): string | undefined {
  const why = /fatal: yaml: (.*)/.exec(said)?.[1];
  if (why === undefined) return undefined;
  const file = join(home, "config.yaml");
  const field = /unknown field `([^`]+)`/.exec(why)?.[1];
  const line = / at line (\d+)/.exec(why)?.[1] ?? lineOf(file, field);
  const reason = why.replace(/ at line \d+( column \d+)?/, "").replace(/, expected one of .*/, "");
  return [
    `Regent can't start: there is a mistake in ${file}${line ? `, line ${line}` : ""}`,
    `  ${reason}`,
    field
      ? `  Take it out: regent config unset ${field}`
      : "  Mend it in a text editor; `regent config validate` checks it",
  ].join("\n");
}
