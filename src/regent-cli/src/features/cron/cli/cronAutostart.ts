// `regent cron autostart`: the Windows task that keeps schedules going. Split
// from cronCommand.ts (file-size rule).
import { spawnSync } from "node:child_process";
import { EXIT } from "@app/cli/exit.ts";
import { out, printError } from "@app/cli/runtime.ts";
import { locateDeacon } from "@shared/infrastructure/deacon/locate.ts";
import { program } from "@shared/infrastructure/helper.ts";
import { style } from "@shared/ui/style.ts";

/** `scripts/uninstall.ps1` removes the task under the same name. */
const TASK_NAME = "RegentDeacon";

// Cron jobs only tick while a deacon runs; without this, closing the last chat
// (or rebooting) silently stops every scheduled task. Registers a logon task
// running the deacon in --keepalive mode; the cron tick lock prevents
// double-firing next to session-spawned deacons. Missed runs fire on the
// first tick after the deacon is back (lateness catch-up).
export function cronAutostart(rest: string[]): number {
  if (process.platform !== "win32") {
    printError("autostart is Windows-only for now (schtasks). Use systemd/launchd manually.");
    return 1;
  }
  const run = (args: string[]) =>
    spawnSync(program("schtasks"), args, { encoding: "utf8", windowsHide: true });
  if (rest[0] === "--remove") {
    const r = run(["/Delete", "/F", "/TN", TASK_NAME]);
    out(r.status === 0 ? `${style.pass("✓")} autostart removed` : (r.stderr ?? "").trim());
    return r.status ?? 1;
  }
  if (rest[0] === "--status") {
    const r = run(["/Query", "/TN", TASK_NAME]);
    out(
      r.status === 0
        ? `${style.pass("✓")} autostart installed (task ${TASK_NAME})`
        : "autostart isn't installed: regent cron autostart",
    );
    return 0;
  }
  if (rest.length > 0) {
    printError("usage: regent cron autostart [--status|--remove]");
    return EXIT.usage;
  }
  const deacon = locateDeacon();
  if (!deacon.ok) {
    printError("Regent's engine is missing. Install Regent again.");
    return 1;
  }
  const create = run([
    "/Create",
    "/F",
    "/SC",
    "ONLOGON",
    "/TN",
    TASK_NAME,
    "/TR",
    `"${deacon.value}" --keepalive`,
  ]);
  if (create.status !== 0) {
    printError((create.stderr ?? "schtasks create failed").trim());
    return 1;
  }
  run(["/Run", "/TN", TASK_NAME]); // start it now, not only at next logon
  out(
    `${style.pass("✓")} autostart is on ${style.grey("(your scheduled tasks run while you are signed in, also with no chat open)")}`,
  );
  out(style.grey("  remove with: regent cron autostart --remove"));
  return 0;
}
