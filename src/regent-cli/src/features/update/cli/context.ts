// What the update commands know about this computer. The tests build their own.
import { existsSync, readdirSync } from "node:fs";
import { homedir } from "node:os";
import { join } from "node:path";
import { CLI_VERSION } from "@app/cli/help.ts";
import { ownerIo } from "@app/cli/ownerIo.ts";
import { regentHome } from "@shared/infrastructure/deacon/locate.ts";
import { findInstall, type Where } from "../data/install.ts";
import { configProblem, inspect, type Programs } from "../data/programs.ts";
import { platformKey, RELEASES } from "../domain/release.ts";
import { type Signer, signers } from "../domain/signature.ts";

export interface UpdateContext {
  readonly where: Where;
  /** The version of the program that is running. */
  readonly running: string;
  readonly platform: string;
  /** The release address. It comes from this program, never from a file or a server. */
  readonly releases: string;
  /** Who may sign a release. Empty: releases aren't signed yet. */
  readonly signers: readonly Signer[];
  /** Every folder with settings and a database that the new engine will open. */
  readonly homes: readonly string[];
  readonly programs: Programs;
  readonly line: (message: string) => void;
  readonly ask: (question: string) => Promise<boolean>;
}

/** This computer, seen by the installer's own rules (scripts/install.sh, install.ps1). */
export function whereAmI(): Where {
  const usual = join(homedir(), ".regent");
  const { REGENT_HOME, REGENT_LINK_DIR, REGENT_DEACON_PATH } = process.env;
  return {
    exe: process.execPath,
    roots: REGENT_HOME ? [REGENT_HOME, usual] : [usual],
    linkDir: REGENT_LINK_DIR || join(homedir(), ".local", "bin"),
    pin: REGENT_DEACON_PATH,
  };
}

/** What a login entry should start: the launcher, which follows every update. */
export function lastingPath(where: Where = whereAmI()): string {
  try {
    const { launcher } = findInstall({ ...where, pin: undefined });
    return existsSync(launcher) ? launcher : where.exe;
  } catch {
    return where.exe; // the App's own copy, or a run from source
  }
}

export function currentContext(): UpdateContext {
  return {
    where: whereAmI(),
    running: CLI_VERSION,
    platform: platformKey(),
    releases: RELEASES,
    signers,
    homes: dataHomes(),
    programs: { inspect, configProblem },
    line: ownerIo.line,
    ask: ownerIo.ask,
  };
}

/** The normal home and every profile: they all start the engine that gets installed. */
function dataHomes(): string[] {
  const profiles = join(homedir(), ".regent-profiles");
  const named = existsSync(profiles) ? readdirSync(profiles).map((n) => join(profiles, n)) : [];
  const all = [...whereAmI().roots, regentHome(""), ...named];
  const used = (home: string) =>
    existsSync(join(home, "config.yaml")) || existsSync(join(home, "state.db"));
  return [...new Set(all)].filter(used);
}
