// `regent auth status|operator|revoke`: who may talk to Regent over chat, kept
// in $REGENT_HOME/gateway-auth.json. Pairing itself happens over chat (pairing
// codes). The gateway reads the file for every message, so a change here works
// at once.
import { mkdirSync, readFileSync, renameSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { out, printError } from "@app/cli/runtime.ts";
import { regentHome } from "@shared/infrastructure/deacon/locate.ts";
import { style } from "@shared/ui/style.ts";

interface AuthSnapshot {
  allow_all?: boolean;
  allowlist?: string[];
  operators?: string[];
  paired?: string[];
}

/** Kept in step with `proves_sender` in the gateway (domain/auth.rs). */
const SENDER_CAN_BE_FAKED = ["email", "twilio_sms", "jira", "azure_devops"];

const authPath = (home: string): string => join(home, "gateway-auth.json");

function readSnapshot(home: string): AuthSnapshot | null {
  try {
    return JSON.parse(readFileSync(authPath(home), "utf8")) as AuthSnapshot;
  } catch {
    return null;
  }
}

function saveSnapshot(home: string, snap: AuthSnapshot): void {
  mkdirSync(home, { recursive: true });
  const tmp = join(home, `gateway-auth.json.tmp.${process.pid}`);
  writeFileSync(tmp, JSON.stringify(snap, null, 2));
  renameSync(tmp, authPath(home));
}

const without = (users: string[] | undefined, user: string): string[] =>
  (users ?? []).filter((u) => u !== user);

export function authCommand(profile: string, args: string[]): number {
  const home = regentHome(profile);
  const [sub, target] = args;

  if (sub === "revoke") {
    if (!target) {
      printError("usage: regent auth revoke <user-key>   (e.g. telegram:12345)");
      return 1;
    }
    const snap = readSnapshot(home);
    if (!snap) {
      printError("no pairing state (gateway-auth.json not found)");
      return 1;
    }
    const known = [...(snap.allowlist ?? []), ...(snap.operators ?? []), ...(snap.paired ?? [])];
    if (!known.includes(target)) {
      printError(`no paired/allowed user '${target}'`);
      return 1;
    }
    saveSnapshot(home, {
      ...snap,
      allowlist: without(snap.allowlist, target),
      operators: without(snap.operators, target),
      paired: without(snap.paired, target),
    });
    out(`revoked ${style.teal(target)}`);
    out(
      style.grey("(anyone in REGENT_ALLOWED_USERS keeps their access until you remove them there)"),
    );
    return 0;
  }

  if (sub === "operator") {
    if (!target || !/^[^:\s]+:\S+$/.test(target)) {
      printError("usage: regent auth operator <user-key>   (e.g. telegram:12345)");
      return 1;
    }
    if (SENDER_CAN_BE_FAKED.includes(target.split(":")[0] ?? "")) {
      printError(
        "nobody can be an operator there: a sender's name can be faked, so Regent treats everyone as a guest",
      );
      return 1;
    }
    const snap = readSnapshot(home) ?? {};
    saveSnapshot(home, {
      ...snap,
      operators: [...without(snap.operators, target), target],
      paired: without(snap.paired, target),
    });
    out(`${style.teal(target)} is an operator now: they can use Regent as you do`);
    if (target.startsWith("wechat:"))
      out(
        style.grey(
          "(in WeChat only once WECHAT_ENCODING_AES_KEY is saved: without it everyone there is a guest)",
        ),
      );
    return 0;
  }

  // Default: status.
  const snap = readSnapshot(home);
  if (!snap) {
    out(style.grey("no pairing state yet (gateway hasn't run, or no devices paired)"));
    return 0;
  }
  out(style.heading("Gateway auth"));
  out(`  ${"allow all".padEnd(12)} ${snap.allow_all ? style.gold("yes") : "no"}`);
  const operators = [...new Set([...(snap.allowlist ?? []), ...(snap.operators ?? [])])];
  const groups: [string, string[]][] = [
    ["operators", operators],
    ["guests", snap.paired ?? []],
  ];
  for (const [name, users] of groups) {
    out(`  ${name.padEnd(12)} ${users.length === 0 ? style.grey("none") : ""}`);
    for (const u of users) out(`    ${style.teal(u)}`);
  }
  return 0;
}
