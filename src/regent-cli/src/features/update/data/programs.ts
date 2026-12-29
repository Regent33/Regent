// Asks the programs in one folder what they are. They run in an empty home that
// is deleted afterwards, so a check never opens or converts the owner's data.
import { mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { runDeaconConfigIn } from "@features/inspect/cli/deaconConfig.ts";
import { connectHealthyDeacon } from "@shared/infrastructure/deacon/connect.ts";
import { spawnDeaconChild } from "@shared/infrastructure/deacon/spawn.ts";
import { HELPER_FOLDER } from "@shared/infrastructure/helper.ts";
import { UpdateProblem } from "../domain/problem.ts";

export interface Facts {
  readonly version: string;
  /** The database format the engine writes; null when it doesn't say. */
  readonly storeSchema: number | null;
}

/** What the update needs to know about the programs in a folder. */
export interface Programs {
  inspect(dir: string): Promise<Facts>;
  configProblem(dir: string, home: string): string | null;
}

const EXE = process.platform === "win32" ? ".exe" : "";
const START_MS = 60_000; // a virus scanner reads a new 100 MB program first

export async function inspect(dir: string): Promise<Facts> {
  const refuse = (what: string) =>
    new UpdateProblem(
      "start the programs",
      `the programs in ${dir} don't work here: ${what}`,
      "Keep the version you have, and report this with the text above.",
    );
  const home = mkdtempSync(join(tmpdir(), "regent-check-"));
  try {
    writeFileSync(join(home, "config.yaml"), "memory:\n  embeddings: false\n"); // no model download
    const version = cliVersion(join(dir, `regent-cli${EXE}`), home);
    if (version === null) throw refuse("regent-cli doesn't start");
    const engine = await connectHealthyDeacon(home, {
      candidates: [join(dir, `regent-deacon${EXE}`)],
      timeoutMs: START_MS,
      spawn: (path) => spawnDeaconChild(path, home, { REGENT_NO_UPDATE_CHECK: "1" }),
    });
    if (!engine.ok) throw refuse(engine.error.message);
    const { client } = engine.value;
    const health = await client.call<Health>("health", {}, START_MS);
    await client.close();
    if (!health.ok) throw refuse(health.error.message);
    if (health.value?.version !== version) {
      throw refuse(`the command line is ${version} and the engine is ${health.value?.version}`);
    }
    const schema = health.value.protocols?.store_schema;
    return { version, storeSchema: typeof schema === "number" ? schema : null };
  } finally {
    // Leftovers in the temp folder are no reason to fail an update.
    try {
      rmSync(home, { recursive: true, force: true, maxRetries: 5, retryDelay: 200 });
    } catch {}
  }
}

interface Health {
  readonly version?: string;
  readonly protocols?: { readonly store_schema?: unknown };
}

function cliVersion(path: string, home: string): string | null {
  try {
    const run = Bun.spawnSync([path, "version"], {
      cwd: HELPER_FOLDER, // an older one obeys a bunfig.toml lying where it stands
      env: { ...process.env, REGENT_HOME: home, NO_COLOR: "1" },
      timeout: START_MS,
    });
    return /^regent (\S+)/.exec(run.stdout.toString())?.[1] ?? null;
  } catch {
    return null;
  }
}

/** Why the engine in `dir` can't read the settings in `home`, or null when it can. */
export function configProblem(dir: string, home: string): string | null {
  const answer = runDeaconConfigIn(home, ["validate"], [join(dir, `regent-deacon${EXE}`)]);
  return answer.status === "ok" ? null : answer.detail;
}
