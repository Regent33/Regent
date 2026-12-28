// A copy of the settings and, when a new version changes its format, of the
// database, made before the switch. Regent never puts one back by itself: that
// would throw away every chat since then.
import { Database } from "bun:sqlite";
import { copyFileSync, existsSync, mkdirSync, readdirSync } from "node:fs";
import { join } from "node:path";
import { UpdateProblem } from "../domain/problem.ts";

const stop = (home: string, cause: unknown) =>
  new UpdateProblem(
    "back up your data",
    `${join(home, "state.db")} can't be read or copied (${cause instanceof Error ? cause.message : cause})`,
    "Close every Regent window, check that the disk has room, then try again.",
  );

/** The format number of the database in `home`, or null when there is no database. */
export function storeSchema(home: string): number | null {
  const path = join(home, "state.db");
  if (!existsSync(path)) return null;
  try {
    return schemaOf(path);
  } catch (cause) {
    throw stop(home, cause);
  }
}

function schemaOf(path: string): number {
  const db = new Database(path, { readonly: true });
  try {
    const row = db.query("SELECT version FROM schema_version LIMIT 1").get();
    const version = (row as { version?: unknown } | null)?.version;
    if (typeof version !== "number") throw new Error("it has no format number");
    return version;
  } finally {
    db.close();
  }
}

const folderIn = (home: string) => join(home, "update", "backups");

/** Copies what `home` has into a new folder and returns that folder. */
export function backUp(home: string, before: string, withDatabase: boolean): string {
  const stamp = new Date().toISOString().replace(/[:.]/g, "-");
  let folder = join(folderIn(home), `${stamp}-before-${before}`);
  while (existsSync(folder)) folder += "-again";
  try {
    mkdirSync(folder, { recursive: true, mode: 0o700 });
    const settings = join(home, "config.yaml");
    if (existsSync(settings)) copyFileSync(settings, join(folder, "config.yaml"));
    if (withDatabase) copyDatabase(join(home, "state.db"), join(folder, "state.db"));
  } catch (cause) {
    throw stop(home, cause);
  }
  return folder;
}

/** SQLite makes the copy, so it is whole even while an engine is writing. */
function copyDatabase(from: string, to: string): void {
  const source = new Database(from, { readonly: true });
  try {
    source.run("PRAGMA busy_timeout = 10000");
    source.run("VACUUM INTO ?", [to]);
  } finally {
    source.close();
  }
  const copy = new Database(to, { readonly: true });
  const verdict = copy.query("PRAGMA quick_check").get() as { quick_check?: string } | null;
  copy.close();
  if (verdict?.quick_check !== "ok" || schemaOf(to) !== schemaOf(from)) {
    throw new Error("the copy didn't pass its check");
  }
}

/** The backups in `home`, oldest first. */
export function backupsOf(home: string): string[] {
  const folder = folderIn(home);
  if (!existsSync(folder)) return [];
  return readdirSync(folder)
    .sort()
    .map((name) => join(folder, name));
}
