// `regent debug` — assemble a redacted bug-report bundle under
// $REGENT_HOME/debug/: system info, a secret-stripped copy of config.yaml, and
// the latest deacon logs. Secrets (.env) and conversation content (state.db)
// are deliberately excluded. Pure CLI (host filesystem), no deacon round-trip.
import { existsSync, mkdirSync, readdirSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { out, printError } from "@app/cli/runtime.ts";
import { BRAND } from "@app/config/brand.ts";
import { regentHome } from "@shared/infrastructure/deacon/locate.ts";
import { style } from "@shared/ui/style.ts";

// The App's report (src-tauri/src/diagnostics.rs) hides the same: words that
// name a secret, then the places where one can stand under any name (a
// connector's command line, environment and headers, a webhook's address).
const SECRET_WORD =
  /key|token|secret|password|passwd|auth|credential|cookie|args|env|header|webhook/i;
const HIDDEN = "***redacted***";

/** A line that names a secret loses its value, and so does everything nested
 *  under it: lists, `{a: b}` maps, text over several lines. */
export function redactYaml(text: string): string {
  const kept: string[] = [];
  let under: number | undefined;
  for (const line of text.split(/\r?\n/)) {
    const body = line.trimStart();
    const indent = line.length - body.length;
    const nested = body === "" || indent > (under ?? 0) || body.startsWith("- ");
    if (under !== undefined && indent >= (body === "" ? 0 : under) && nested) continue;
    under = undefined;
    const word = SECRET_WORD.exec(line);
    if (word === null) {
      kept.push(line.replace(/:\/\/[^/\s]*@/, `://${HIDDEN}@`));
      continue;
    }
    const end = word.index + word[0].length;
    const sign = line.slice(end).search(/[:=]/);
    kept.push(`${line.slice(0, sign === -1 ? end : end + sign + 1)} ${HIDDEN}`);
    under = indent;
  }
  return kept.join("\n");
}

/** Logs from before 2026-12-23 hold a scheduled job's whole answer, and those
 * from before 2026-12-28 what was learned from a chat. */
export const withoutAnswers = (log: string): string =>
  log.replace(/ (summary|outcome)=.*$/gm, " $1=(left out)");

export function debugCommand(profile: string): number {
  const home = regentHome(profile);
  if (!existsSync(home)) {
    printError(`no Regent folder at ${home}. Run \`regent setup\` first`);
    return 1;
  }
  const stamp = new Date().toISOString().replace(/[:.]/g, "-");
  const bundle = join(home, "debug", `regent-debug-${stamp}`);
  mkdirSync(bundle, { recursive: true });
  const included: string[] = [];

  const sys = [
    `regent ${BRAND.version}`,
    `generated   ${new Date().toISOString()}`,
    `platform    ${process.platform} ${process.arch}`,
    `runtime     bun ${process.versions.bun ?? "-"} · node ${process.versions.node ?? "-"}`,
    `REGENT_HOME ${home}`,
    `cwd         ${process.cwd()}`,
  ].join("\n");
  writeFileSync(join(bundle, "system.txt"), `${sys}\n`);
  included.push("system.txt");

  const cfg = join(home, "config.yaml");
  if (existsSync(cfg)) {
    writeFileSync(join(bundle, "config.redacted.yaml"), redactYaml(readFileSync(cfg, "utf8")));
    included.push("config.redacted.yaml");
  }

  const logsDir = join(home, "logs");
  if (existsSync(logsDir)) {
    const logs = readdirSync(logsDir)
      .filter((f) => f.startsWith("regent.log"))
      .sort()
      .slice(-3);
    for (const f of logs) {
      writeFileSync(join(bundle, f), withoutAnswers(readFileSync(join(logsDir, f), "utf8")));
      included.push(f);
    }
  }

  writeFileSync(
    join(bundle, "README.txt"),
    `${[
      "Regent debug bundle, to attach to a bug report.",
      "The logs can name your files, folders and websites. Read them before you share this.",
      "",
      "Included:",
      ...included.map((f) => `  - ${f}`),
      "",
      "Deliberately excluded (may contain secrets or private content):",
      "  - .env       (provider API keys)",
      "  - state.db   (conversation history, memory graph)",
    ].join("\n")}\n`,
  );
  included.push("README.txt");

  out(style.pass("✓ debug bundle written"));
  out(`  ${bundle}`);
  out(`  ${style.grey(`${included.length} files · secrets and conversation history excluded`)}`);
  return 0;
}
