// A stand-in for both Regent programs, compiled by fakeRegent.ts for the update
// tests and started under two names: as regent-cli it prints a version, as
// regent-deacon it answers `health` and `config validate`. What it says comes
// from the file regent-facts beside it.
import { readFileSync } from "node:fs";
import { basename, dirname, join } from "node:path";

export interface FakeFacts {
  readonly version: string;
  readonly schema?: number;
  /** What its engine says instead of starting. */
  readonly broken?: string;
  /** A word it can't stand in config.yaml. */
  readonly rejects?: string;
}

async function main(): Promise<void> {
  const dir = dirname(process.execPath);
  const facts = JSON.parse(readFileSync(join(dir, "regent-facts"), "utf8")) as FakeFacts;
  const args = process.argv.slice(2);
  if (basename(process.execPath).startsWith("regent-cli")) {
    process.stdout.write(`regent ${facts.version}\n`);
    return;
  }
  if (facts.broken) {
    process.stderr.write(`fatal: ${facts.broken}\n`);
    process.exit(1);
  }
  if (args[0] === "config") {
    let settings = "";
    try {
      settings = readFileSync(join(process.env.REGENT_HOME ?? "", "config.yaml"), "utf8");
    } catch {}
    const bad = facts.rejects !== undefined && settings.includes(facts.rejects);
    const answer = bad
      ? { status: "invalid", detail: `unknown field ${facts.rejects}` }
      : { status: "ok" };
    process.stdout.write(`${JSON.stringify(answer)}\n`);
    return;
  }
  for await (const line of console) {
    const { id } = JSON.parse(line) as { id: number };
    const result = { version: facts.version, protocols: { store_schema: facts.schema } };
    process.stdout.write(`${JSON.stringify({ jsonrpc: "2.0", id, result })}\n`);
  }
}

if (import.meta.main) await main();
