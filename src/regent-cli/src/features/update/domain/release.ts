// Reads the release list (regent-manifest.json). It says which version is out
// and the name, size and SHA-256 of each file. It never says where to download:
// that address is built in this program, and a file name is only accepted when
// it is the one this program would have chosen itself.
import { UpdateProblem } from "./problem.ts";

export const RELEASES = "https://github.com/Regent33/Regent/releases";
export const MANIFEST_NAME = "regent-manifest.json";
export const MAX_MANIFEST = 128 * 1024; // the same limit the engine uses
const MAX_ARCHIVE = 1024 * 1024 * 1024;
const VERSION = /^(0|[1-9]\d{0,5})(\.(0|[1-9]\d{0,5})){2}$/;

export interface Release {
  readonly version: string;
  readonly name: string;
  readonly sha256: string;
  readonly size: number;
  /** The list names a signing key. Checking signatures isn't built yet. */
  readonly signed: boolean;
}

export const isVersion = (text: string): boolean => VERSION.test(text);

/** Above zero when `a` is newer than `b`. */
export function compareVersions(a: string, b: string): number {
  const [x, y] = [a.split(".").map(Number), b.split(".").map(Number)];
  return [0, 1, 2].map((i) => (x[i] ?? 0) - (y[i] ?? 0)).find((d) => d !== 0) ?? 0;
}

export function platformKey(os: string = process.platform, cpu: string = process.arch): string {
  const system = new Map([
    ["win32", "windows"],
    ["darwin", "macos"],
    ["linux", "linux"],
  ]).get(os);
  const chip = new Map([
    ["x64", "x86_64"],
    ["arm64", "aarch64"],
  ]).get(cpu);
  if (system && chip) return `${system}-${chip}`;
  throw new UpdateProblem(
    "find the release",
    `there is no Regent release for ${os} ${cpu}`,
    "Build Regent from source instead.",
  );
}

export function readRelease(text: string, platform: string): Release {
  const refuse = (what: string) =>
    new UpdateProblem("read the release list", what, `Look at the release page: ${RELEASES}`);
  if (text.length > MAX_MANIFEST) throw refuse("the release list is too large");
  let list: unknown;
  try {
    list = JSON.parse(text);
  } catch {
    throw refuse("the release list can't be read");
  }
  if (at(list, "schema") !== 1)
    throw refuse("the release list has a format this Regent can't read");
  const stable = at(list, "channels", "stable");
  const version = at(stable, "version");
  if (typeof version !== "string" || !isVersion(version)) {
    throw refuse("the release list has no usable version number");
  }
  const file = at(stable, "components", "core", "assets", platform);
  if (file === undefined) throw refuse(`Regent ${version} has no download for ${platform}`);
  const name = `regent-${platform}.${platform.startsWith("windows") ? "zip" : "tar.gz"}`;
  if (at(file, "name") !== name) {
    throw refuse(`the release list names a file that is not the official name, ${name}`);
  }
  const [sha256, size] = [at(file, "sha256"), at(file, "size")];
  const sized =
    typeof size === "number" && Number.isInteger(size) && size > 0 && size <= MAX_ARCHIVE;
  if (!sized || typeof sha256 !== "string" || !/^[0-9a-f]{64}$/.test(sha256)) {
    throw refuse(`the release list has no usable size or checksum for ${name}`);
  }
  const key = at(list, "signing_key_id");
  return { version, name, sha256, size, signed: typeof key === "string" && key !== "" };
}

/** The value at a path of own keys, or undefined. */
function at(value: unknown, ...path: string[]): unknown {
  let here = value;
  for (const key of path) {
    if (typeof here !== "object" || here === null || !Object.hasOwn(here, key)) return undefined;
    here = (here as Record<string, unknown>)[key];
  }
  return here;
}
