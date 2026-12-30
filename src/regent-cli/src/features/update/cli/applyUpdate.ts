// `regent update --apply` and `--archive <file>`: put a checked release beside
// the active version, start its programs once, then switch (ADR-041). Every step
// before the switch works in its own folder, so stopping anywhere is harmless.
import { existsSync, mkdirSync, readdirSync, readFileSync, rmSync, statfsSync } from "node:fs";
import { basename, dirname, join } from "node:path";
import { backUp, storeSchema } from "../data/backups.ts";
import { checkFile, download, fetchText } from "../data/download.ts";
import {
  FIRST_COPY,
  findInstall,
  history,
  type Install,
  launcherInPlace,
  moveInto,
  switchTo,
  takeLock,
} from "../data/install.ts";
import { unpack } from "../data/unpack.ts";
import { UpdateProblem } from "../domain/problem.ts";
import {
  compareVersions,
  MANIFEST_NAME,
  MAX_MANIFEST,
  type Release,
  readRelease,
} from "../domain/release.ts";
import { isSigned, MAX_SIGNATURE, notSigned } from "../domain/signature.ts";
import type { UpdateContext } from "./context.ts";

export interface ApplyOptions {
  /** A downloaded archive, with regent-manifest.json and its .sig in the same folder. */
  readonly archive?: string;
  /** Don't ask before the first update of an installation. */
  readonly yes?: boolean;
}

/** True when the newest version is active afterwards, false when the owner said no. */
export async function applyUpdate(ctx: UpdateContext, options: ApplyOptions): Promise<boolean> {
  const place = findInstall(ctx.where);
  const release = readRelease(await releaseList(ctx, options.archive), ctx.platform);
  if (!isNewer(ctx, place, release)) return true;
  if (!launcherInPlace(place) && !(await agreed(ctx, place, release, options))) return false;

  const unlock = takeLock(place.versions);
  try {
    if (!isNewer(ctx, place, release)) return true; // another update was faster
    clearLeftovers(place.versions);
    const ready = join(place.versions, release.version);
    const unpacked = existsSync(ready);
    if (unpacked) ctx.line(`Regent ${release.version} is already in ${ready}.`);
    const folder = unpacked ? ready : await prepare(ctx, place, release, options.archive);

    ctx.line("Starting the new programs once, in an empty folder…");
    const facts = await ctx.programs.inspect(folder);
    if (facts.version !== release.version) {
      throw new UpdateProblem(
        "start the programs",
        `the programs in ${folder} say they are ${facts.version}, not ${release.version}`,
        "Keep the version you have, and report this.",
      );
    }
    protectData(ctx, folder, release.version, facts.storeSchema);
    if (!unpacked) moveInto(folder, ready);
    const past = history(place).filter((entry) => entry !== release.version);
    switchTo(place, [release.version, ...past]);
  } finally {
    clearLeftovers(place.versions);
    unlock();
  }
  ctx.line(
    `✓ Regent ${release.version} is installed. The next \`regent\` you start is the new one.`,
  );
  ctx.line("  Windows that are open now keep running the old one until you close them.");
  ctx.line("  Go back with `regent update --rollback`.");
  return true;
}

/** The release list, signed by one of the keys this program knows. */
async function releaseList(ctx: UpdateContext, archive?: string): Promise<string> {
  const list = await releaseFile(ctx, MANIFEST_NAME, MAX_MANIFEST, archive);
  if (ctx.signers.length === 0) {
    ctx.line("Signature: not checked. Regent releases aren't signed yet.");
    return list;
  }
  const signature = await releaseFile(ctx, `${MANIFEST_NAME}.sig`, MAX_SIGNATURE, archive).catch(
    (cause) => {
      const why = cause instanceof Error ? cause.message : String(cause);
      throw notSigned(`the release list has no signature: ${why}`);
    },
  );
  if (!isSigned(list, signature, ctx.signers)) {
    throw notSigned("the release list isn't signed by Regent. Somebody may have changed it");
  }
  ctx.line("Signature: the release list is signed by Regent.");
  return list;
}

async function releaseFile(
  ctx: UpdateContext,
  name: string,
  limit: number,
  archive?: string,
): Promise<string> {
  if (!archive) return fetchText(`${ctx.releases}/latest/download/${name}`, limit);
  const path = join(dirname(archive), name);
  try {
    return readFileSync(path, "utf8");
  } catch {
    throw new UpdateProblem(
      "read the release list",
      `${path} can't be opened`,
      `Download ${name} from the same release and put it next to the archive.`,
    );
  }
}

/** False when that version is active already. An older one is refused. */
function isNewer(ctx: UpdateContext, place: Install, release: Release): boolean {
  const [active = FIRST_COPY] = history(place);
  const now = active === FIRST_COPY ? ctx.running : active;
  const step = compareVersions(release.version, now);
  if (step < 0) {
    throw new UpdateProblem(
      "compare the versions",
      `Regent ${release.version} is older than the ${now} you have`,
      "To go back to the version before, use `regent update --rollback`.",
    );
  }
  if (step === 0) ctx.line(`✓ You have the newest version, Regent ${now}.`);
  return step > 0;
}

/** An installation without a versions folder gets the plan first. */
async function agreed(
  ctx: UpdateContext,
  place: Install,
  release: Release,
  options: ApplyOptions,
): Promise<boolean> {
  ctx.line(`This is the first update of this installation. What will happen:`);
  ctx.line(`  - Regent ${release.version} goes into a new folder in ${place.versions}.`);
  ctx.line(`  - Your current programs in ${place.bin} stay as they are.`);
  ctx.line(`  - One small file changes, ${place.launcher}: it starts the version you chose.`);
  ctx.line("  - Your settings, keys, chats and skills stay where they are.");
  ctx.line("  - `regent update --rollback` goes back to the current programs.");
  if (options.yes || (await ctx.ask("Go on?"))) return true;
  ctx.line("Nothing was changed. To go on without the question, add --yes.");
  return false;
}

/** Gets the archive, checks it and unpacks it into a folder that nothing starts from. */
async function prepare(
  ctx: UpdateContext,
  place: Install,
  release: Release,
  local?: string,
): Promise<string> {
  const target = join(place.versions, release.version);
  const free = statfsSync(place.versions);
  const needed = release.size * 5; // the archive, and about four times that unpacked
  if (free.bavail * free.bsize < needed) {
    throw new UpdateProblem(
      "check the free space",
      `the disk with ${place.versions} needs ${megabytes(needed)} free`,
      "Make room, then try again.",
    );
  }
  let archive = local;
  if (!archive) {
    mkdirSync(`${target}.download`);
    archive = join(`${target}.download`, release.name);
    ctx.line(`Downloading Regent ${release.version} (${megabytes(release.size)})…`);
    let shown = 0;
    await download(
      `${ctx.releases}/download/v${release.version}/${release.name}`,
      archive,
      release.size,
      (part) => {
        const tenth = Math.floor(part * 10);
        if (tenth > shown) ctx.line(`  ${tenth * 10}%`);
        shown = Math.max(shown, tenth);
      },
    );
  }
  await checkFile(archive, release);
  ctx.line(`Checked ${basename(archive)}: name, size and SHA-256 match the release list.`);
  mkdirSync(`${target}.staging`);
  await unpack(archive, `${target}.staging`);
  return `${target}.staging`;
}

const megabytes = (bytes: number): string => `${Math.ceil(bytes / 1024 / 1024)} MB`;

/** Refuses what the new engine can't read, and copies what it is going to convert. */
function protectData(
  ctx: UpdateContext,
  folder: string,
  version: string,
  newSchema: number | null,
): void {
  const convert = new Map<string, boolean>();
  for (const home of ctx.homes) {
    const problem = ctx.programs.configProblem(folder, home);
    if (problem !== null) {
      throw new UpdateProblem(
        "read your settings",
        `Regent ${version} can't read ${join(home, "config.yaml")}: ${problem}`,
        "Run `regent config validate`, repair that setting, then try again.",
      );
    }
    const schema = storeSchema(home);
    if (schema !== null && newSchema !== null && schema > newSchema) {
      throw new UpdateProblem(
        "check your database",
        `a newer Regent than ${version} already converted ${join(home, "state.db")}`,
        "Install that newer version instead.",
      );
    }
    convert.set(home, schema !== null && (newSchema === null || schema < newSchema));
  }
  for (const [home, database] of convert) {
    const copy = backUp(home, version, database);
    ctx.line(`Copied your settings${database ? " and database" : ""} to ${copy}.`);
  }
}

/** What an update that was stopped or killed left behind. The caller has the lock. */
function clearLeftovers(versions: string): void {
  for (const name of readdirSync(versions)) {
    if (!/^[\d.]+\.(staging|download)$/.test(name)) continue;
    const options = { recursive: true, force: true, maxRetries: 10, retryDelay: 200 };
    try {
      rmSync(join(versions, name), options);
    } catch {} // still being scanned; the next update clears it
  }
}
