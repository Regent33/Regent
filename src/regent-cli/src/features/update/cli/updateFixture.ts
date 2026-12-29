// A one-line installation of Regent 0.2.0 with some user data, and a local
// server that offers a made-up release, for the tests of the update commands.
import { Database } from "bun:sqlite";
import { existsSync, mkdirSync, readdirSync, readFileSync, symlinkSync } from "node:fs";
import { join, relative } from "node:path";
import { CLI, ENGINE } from "../data/fakeRegent.ts";
import { type Item, put, sha256, tarGz, temp, zip } from "../data/updateHarness.ts";
import { UpdateProblem } from "../domain/problem.ts";
import { MANIFEST_NAME, platformKey } from "../domain/release.ts";
import type { UpdateContext } from "./context.ts";

export const PLATFORM = platformKey();
const WINDOWS = PLATFORM.startsWith("windows");
export const ASSET = `regent-${PLATFORM}.${WINDOWS ? "zip" : "tar.gz"}`;
export const pack = WINDOWS ? zip : tarGz;

interface Told {
  readonly version: string;
  readonly schema?: number;
  readonly broken?: string;
  readonly rejects?: string;
}

/** The programs are text files here; their text is what `inspect` would find out. */
export const programs = (told: Told): Item[] => [
  { name: CLI, data: JSON.stringify(told) },
  { name: ENGINE, data: "engine" },
];
const tell = (dir: string): Told => JSON.parse(readFileSync(join(dir, CLI), "utf8"));

export function manifest(version: string, archive: Buffer, extra: object = {}) {
  const file = { name: ASSET, sha256: sha256(archive), size: archive.length, ...extra };
  const components = { core: { version, assets: { [PLATFORM]: file } } };
  return { schema: 1, channels: { stable: { version, components } } };
}

export function installation(schema = 12) {
  const home = join(temp(), ".regent");
  const bin = join(home, "bin");
  for (const { name, data } of programs({ version: "0.2.0", schema })) put(bin, name, data ?? "");
  put(bin, WINDOWS ? "regent.cmd" : "notes", "the installer's own file");
  const linkDir = temp();
  if (!WINDOWS) symlinkSync(join(bin, CLI), join(linkDir, "regent"));
  put(home, "config.yaml", "model: mine\n");
  put(join(home, "skills"), "mine.md", "a skill");
  put(join(home, "sessions"), "one.json", "a chat");
  setSchema(home, schema);

  const said: string[] = [];
  const context: UpdateContext = {
    where: { exe: join(bin, CLI), roots: [home], linkDir },
    running: "0.2.0",
    platform: PLATFORM,
    releases: "http://127.0.0.1:9/releases",
    signers: [],
    homes: [home],
    programs: {
      async inspect(dir) {
        const told = tell(dir);
        if (told.broken) throw new UpdateProblem("start the programs", told.broken, "Report it.");
        return { version: told.version, storeSchema: told.schema ?? null };
      },
      configProblem(dir, of) {
        const { rejects } = tell(dir);
        const settings = readFileSync(join(of, "config.yaml"), "utf8");
        return rejects && settings.includes(rejects) ? `unknown field ${rejects}` : null;
      },
    },
    line: (message) => said.push(message),
    ask: async () => false,
  };
  return { home, bin, versions: join(home, "versions"), context, said };
}

export function setSchema(home: string, version: number): void {
  const db = new Database(join(home, "state.db"));
  db.run("CREATE TABLE IF NOT EXISTS schema_version (version INTEGER NOT NULL)");
  db.run("DELETE FROM schema_version");
  db.run("INSERT INTO schema_version VALUES (?)", [version]);
  db.close();
}

/** Serves one release the way GitHub does. `list` and `archive` can be changed later. */
export function releaseServer(version: string, archive: Buffer) {
  const list = manifest(version, archive) as unknown;
  const offer = {
    list,
    archive,
    signature: undefined as string | undefined,
    asked: [] as string[],
  };
  const server = Bun.serve({
    port: 0,
    async fetch(request) {
      const path = new URL(request.url).pathname;
      offer.asked.push(path);
      if (path === `/releases/latest/download/${MANIFEST_NAME}`) return Response.json(offer.list);
      if (
        path === `/releases/latest/download/${MANIFEST_NAME}.sig` &&
        offer.signature !== undefined
      )
        return new Response(offer.signature);
      if (path === `/releases/download/v${version}/${ASSET}`)
        return new Response(new Uint8Array(offer.archive));
      return new Response("not here", { status: 404 });
    },
  });
  return { offer, server, address: `http://127.0.0.1:${server.port}/releases` };
}

/** Every file of the installation and its content, without what an update adds. */
export function snapshot(home: string): Record<string, string> {
  const files: Record<string, string> = {};
  const walk = (dir: string) => {
    for (const entry of readdirSync(dir, { withFileTypes: true })) {
      const path = join(dir, entry.name);
      if (entry.isDirectory()) walk(path);
      else files[relative(home, path)] = sha256(readFileSync(path));
    }
  };
  for (const part of ["bin", "skills", "sessions"]) walk(join(home, part));
  for (const name of ["config.yaml", "state.db"])
    files[name] = sha256(readFileSync(join(home, name)));
  return files;
}

/** An archive and its release list in one folder, as someone would carry them on a stick. */
export function stick(version: string, archive: Buffer, name = ASSET): string {
  const dir = temp();
  mkdirSync(dir, { recursive: true });
  put(dir, MANIFEST_NAME, JSON.stringify(manifest(version, archive)));
  return put(dir, name, archive);
}

export const leftovers = (versions: string): string[] =>
  existsSync(versions) ? readdirSync(versions).filter((n) => /staging|download/.test(n)) : [];
