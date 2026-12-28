import { Database } from "bun:sqlite";
import { afterAll, describe, expect, test } from "bun:test";
import { existsSync, readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { backUp, backupsOf, storeSchema } from "./backups.ts";
import { cleanUp, put, temp } from "./updateHarness.ts";

afterAll(cleanUp);

/** Like the engine's own tables: a text key, and a search index that joins on rowid. */
function database(home: string, version = 12): Database {
  const db = new Database(join(home, "state.db"));
  db.run("PRAGMA journal_mode = WAL");
  db.run("CREATE TABLE schema_version (version INTEGER NOT NULL)");
  db.run("INSERT INTO schema_version VALUES (?)", [version]);
  db.run("CREATE TABLE nodes (id TEXT PRIMARY KEY, name TEXT NOT NULL)");
  db.run("CREATE VIRTUAL TABLE nodes_fts USING fts5(name)");
  for (const name of ["alpha", "beta", "gamma"]) {
    db.run("INSERT INTO nodes VALUES (?, ?)", [`id-${name}`, name]);
    db.run("INSERT INTO nodes_fts(rowid, name) SELECT rowid, name FROM nodes WHERE name = ?", [
      name,
    ]);
  }
  db.run("DELETE FROM nodes WHERE name = 'alpha'"); // leaves a gap in the row numbers
  return db;
}

describe("backups", () => {
  test("knows the format of a database, and that there is none yet", () => {
    const home = temp();
    expect(storeSchema(home)).toBeNull();
    expect(existsSync(join(home, "state.db"))).toBe(false);
    database(home, 11).close();
    expect(storeSchema(home)).toBe(11);
  });

  test("copies the database while the engine has it open, with search still right", () => {
    const home = temp();
    const engine = database(home);
    put(home, "config.yaml", "model: x\n");
    const folder = backUp(home, "0.3.0", true);
    engine.run("INSERT INTO nodes VALUES ('late', 'late')"); // the engine isn't blocked

    const copy = new Database(join(folder, "state.db"), { readonly: true });
    const found = copy
      .query("SELECT n.id FROM nodes_fts f JOIN nodes n ON n.rowid = f.rowid WHERE f.name MATCH ?")
      .all("gamma");
    expect(found).toEqual([{ id: "id-gamma" }]);
    copy.close();
    engine.close();
    expect(readFileSync(join(folder, "config.yaml"), "utf8")).toBe("model: x\n");
    expect(backupsOf(home)).toEqual([folder]);
  });

  test("leaves the database out when its format stays the same", () => {
    const home = temp();
    database(home).close();
    put(home, "config.yaml", "model: x\n");
    expect(readdirSync(backUp(home, "0.3.0", false))).toEqual(["config.yaml"]);
  });

  test("a second backup never replaces the first", () => {
    const home = temp();
    put(home, "config.yaml", "a");
    expect(backUp(home, "0.3.0", false)).not.toBe(backUp(home, "0.3.0", false));
    expect(backupsOf(home)).toHaveLength(2);
  });

  test("a damaged database stops the update instead of being copied", () => {
    const home = temp();
    put(
      home,
      "state.db",
      "this is not a database, and it is long enough to be read as one".repeat(9),
    );
    expect(() => storeSchema(home)).toThrow("state.db");
    expect(() => backUp(home, "0.3.0", true)).toThrow("state.db");
  });
});
