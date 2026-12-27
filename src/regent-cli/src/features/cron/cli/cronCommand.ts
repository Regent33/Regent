// `regent cron list|add|remove|pause|resume|run|edit|autostart`.
import { parseFlags } from "@app/cli/args.ts";
import { EXIT } from "@app/cli/exit.ts";
import { idOf } from "@app/cli/pick.ts";
import { out, printError, printJson } from "@app/cli/runtime.ts";
import type { IRpcClient } from "@shared/kernel/contracts.ts";
import { style } from "@shared/ui/style.ts";
import { cronAutostart } from "./cronAutostart.ts";
import { type CronJob, cronLines } from "./cronList.ts";

const FLAGS = {
  name: { type: "string" },
  schedule: { type: "string" },
  prompt: { type: "string" },
} as const;

/** The engine does the jobs, so one has to be running. */
const WHILE_OPEN =
  "while the App or a chat is open (`regent cron autostart` does jobs without either)";

/** The steps that take one job, and what the engine calls them. */
const STEPS = {
  remove: { method: "cron.remove", more: {}, done: "removed" },
  pause: { method: "cron.set_enabled", more: { enabled: false }, done: "paused" },
  resume: { method: "cron.set_enabled", more: { enabled: true }, done: "resumed" },
  run: { method: "cron.run", more: {}, done: `runs within a minute, ${WHILE_OPEN}` },
} as const;

const WHEN = style.grey(
  "  when: 30m · 2h · 1d (every N) · 'in 2h' (once) · 'daily 09:30' · 'once 19:45' · 'once 2026-12-30 09:00' · '30 7 * * 1-5' (a cron line: weekdays at 7:30)",
);

function failed(message: string): number {
  printError(message);
  return EXIT.failure;
}
const usage = (line: string): number => failed(`usage: ${line}`);

/** The job somebody means, by its name or the start of its id. */
async function jobId(client: IRpcClient, typed: string): Promise<string | undefined> {
  const jobs = await client.call<CronJob[]>("cron.list", {}, 30_000);
  return idOf(jobs.ok && Array.isArray(jobs.value) ? jobs.value : [], typed);
}

/** Says what happened, or that it matches no job (a failure, so a script that
 * mistypes one does not carry on). */
function report(found: boolean, done: string): number {
  if (!found) return failed("no job with that name or id");
  out(done);
  return EXIT.ok;
}

export async function cronCommand(client: IRpcClient, args: string[]): Promise<number> {
  const [sub, ...rest] = args;

  // Local (no deacon RPC): manage the Windows logon task.
  if (sub === "autostart") return cronAutostart(rest);

  if (sub === "add") {
    const { values, positionals } = parseFlags(rest, FLAGS);
    // Help says --name; the name on its own works too.
    const name = values.name || positionals[0];
    if (!name || !values.schedule || !values.prompt) {
      printError("usage: regent cron add <name> --schedule <when> --prompt <text>");
      out(WHEN);
      return 1;
    }
    const res = await client.call<{ id: string }>(
      "cron.add",
      { name, schedule: values.schedule, prompt: values.prompt },
      30_000,
    );
    if (!res.ok) {
      printError(res.error.message);
      if (/invalid schedule/i.test(res.error.message)) {
        out(WHEN);
      }
      return 1;
    }
    out(`added ${style.teal(res.value.id)}`);
    out(style.grey(`  it runs ${WHILE_OPEN}`));
    return 0;
  }

  if (sub === "remove" || sub === "pause" || sub === "resume" || sub === "run") {
    const typed = rest.join(" "); // a name can have several words
    if (!typed) return usage(`regent cron ${sub} <name or id>`);
    const id = await jobId(client, typed);
    if (!id) return EXIT.failure;
    const { method, more, done } = STEPS[sub];
    const res = await client.call<Record<string, boolean>>(method, { id, ...more }, 30_000);
    if (!res.ok) return failed(res.error.message);
    // Each step names its own answer: removed, found or queued.
    return report(Object.values(res.value).includes(true), done);
  }

  if (sub === "edit") {
    const { values, positionals } = parseFlags(rest, FLAGS);
    if (!positionals[0] || (!values.name && !values.schedule && !values.prompt)) {
      return usage(
        "regent cron edit <name or id> [--name <n>] [--schedule <when>] [--prompt <text>]",
      );
    }
    const id = await jobId(client, positionals[0]);
    if (!id) return EXIT.failure;
    const res = await client.call<{ updated: boolean }>("cron.edit", { id, ...values }, 30_000);
    if (!res.ok) return failed(res.error.message);
    return report(res.value.updated, "updated");
  }

  // Default: list.
  const res = await client.call<CronJob[]>("cron.list", {}, 30_000);
  if (!res.ok) {
    printError(res.error.message);
    return 1;
  }
  if (args.includes("--json")) return printJson(res.value);
  if (res.value.length === 0) {
    out(style.grey("no cron jobs"));
    return 0;
  }
  for (const line of cronLines(res.value)) out(line);
  return 0;
}
