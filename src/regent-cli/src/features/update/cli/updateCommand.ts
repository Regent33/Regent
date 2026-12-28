// `regent update` shows what the engine found out and changes nothing.
// `--apply`, `--archive` and `--rollback` change which version starts (ADR-041).
// Those three never start the installed engine, so they also work when it is
// the thing that is broken.
import { type FlagSpec, parseFlags, unknownFlags } from "@app/cli/args.ts";
import { EXIT } from "@app/cli/exit.ts";
import { CLI_VERSION } from "@app/cli/help.ts";
import { out, printError, withClient } from "@app/cli/runtime.ts";
import type { IRpcClient } from "@shared/kernel/contracts.ts";
import { style } from "@shared/ui/style.ts";
import { fetchUpdateStatus } from "../data/checkForUpdate.ts";
import { findInstall } from "../data/install.ts";
import { RELEASES_URL } from "../domain/notice.ts";
import { UpdateProblem } from "../domain/problem.ts";
import { type ApplyOptions, applyUpdate } from "./applyUpdate.ts";
import { currentContext, whereAmI } from "./context.ts";
import { rollBack } from "./rollBack.ts";

export interface UpdateOutput {
  readonly line: (message: string) => void;
  readonly error: (message: string) => void;
}

const defaultOutput: UpdateOutput = { line: out, error: printError };

/** What the options start. The tests put their own here. */
export interface UpdateActions {
  status(): Promise<number>;
  /** False when the owner said no. */
  apply(options: ApplyOptions): Promise<boolean>;
  rollback(): Promise<unknown>;
}

const actionsFor = (profile: string): UpdateActions => ({
  status: () => withClient(profile, (client) => showStatus(client)),
  apply: (options) => applyUpdate(currentContext(), options),
  rollback: () => rollBack(currentContext()),
});

const FLAGS: Record<string, FlagSpec> = {
  check: { type: "boolean" },
  apply: { type: "boolean" },
  archive: { type: "string" },
  rollback: { type: "boolean" },
  yes: { type: "boolean" },
};

export const runUpdate = (profile: string, args: readonly string[]): Promise<number> =>
  updateCommand(args, actionsFor(profile));

export async function updateCommand(
  args: readonly string[],
  actions: UpdateActions,
  output: UpdateOutput = defaultOutput,
): Promise<number> {
  const { values, positionals } = parseFlags(args, FLAGS);
  const { check, apply, archive, rollback, yes = false } = values;
  const jobs = [check, apply ?? archive, rollback].filter((job) => job !== undefined);
  const wrong = unknownFlags(args, FLAGS).length + positionals.length > 0;
  if (wrong || jobs.length > 1 || archive === "") {
    output.error(
      "usage: regent update [--check | --apply | --archive <file> | --rollback] [--yes]",
    );
    return EXIT.usage;
  }
  try {
    if (rollback) await actions.rollback();
    else if (apply || archive) {
      const file = typeof archive === "string" ? { archive } : {};
      const done = await actions.apply({ yes: yes === true, ...file });
      return done ? EXIT.ok : EXIT.failure;
    } else return await actions.status();
    return EXIT.ok;
  } catch (cause) {
    output.error(explain(cause));
    return EXIT.failure;
  }
}

function explain(cause: unknown): string {
  const problem =
    cause instanceof UpdateProblem
      ? cause
      : new UpdateProblem(
          "write the new files",
          cause instanceof Error ? cause.message : String(cause),
          "Check that the disk has room and that you may write to that folder, then try again.",
        );
  return [
    `Stopped at the step "${problem.step}": ${problem.message}.`,
    `  Nothing was changed. You still have Regent ${CLI_VERSION}.`,
    `  ${problem.todo}`,
  ].join("\n");
}

/** How this copy of Regent gets the newer version. */
function howToUpdate(): string {
  try {
    findInstall(whereAmI());
    return "Install it with `regent update --apply`. Your current version stays, so you can go back.";
  } catch (cause) {
    return cause instanceof UpdateProblem ? `Here ${cause.message}. ${cause.todo}` : String(cause);
  }
}

/** The engine looks for a newer Regent as it starts. On a new computer that
 *  answer is a moment away: wait for it, instead of saying nobody looked yet. */
async function whatItFound(client: IRpcClient, patience: number) {
  const until = Date.now() + patience;
  let status = await fetchUpdateStatus(client, 5_000);
  while (status?.source === "never" && !status.note && Date.now() < until) {
    await new Promise((later) => setTimeout(later, 200));
    status = await fetchUpdateStatus(client, 5_000);
  }
  return status;
}

export async function showStatus(
  client: IRpcClient,
  output: UpdateOutput = defaultOutput,
  advice: () => string = howToUpdate,
  patience = 8_000,
): Promise<number> {
  const status = await whatItFound(client, patience);
  if (!status) {
    output.error("the engine couldn't say; run `regent doctor` and try again");
    return 1;
  }

  output.line(style.heading("Regent update"));
  output.line(`  terminal  ${CLI_VERSION}`);
  output.line(`  engine    ${status.current || "unknown"}`);
  output.line(`  newest    ${status.latest ?? "not known yet"}`);
  const source = status.source ?? "unknown";
  if (typeof status.checkedAt === "number") {
    output.line(`  checked   ${new Date(status.checkedAt * 1_000).toLocaleString()}`);
  }
  const mixedInstall = status.current !== CLI_VERSION;
  if (mixedInstall) {
    output.line(
      style.warn(
        `⚠ these two don't belong together: terminal ${CLI_VERSION}, engine ${status.current || "unknown"}`,
      ),
    );
  }
  if (status.note) output.line(style.warn(`⚠ last check: ${status.note}`));

  if (source === "disabled") {
    output.error("looking for updates is switched off (REGENT_NO_UPDATE_CHECK)");
    return 1;
  }
  if (status.latest === null || source === "never") {
    output.error(`couldn't reach GitHub to look for a newer version. See ${RELEASES_URL}`);
    return 1;
  }
  if (mixedInstall) {
    output.error(
      `the terminal and the engine come from different versions; install one complete Regent from ${RELEASES_URL}`,
    );
    return 1;
  }
  if (status.available) {
    output.line(`\nRegent ${status.latest} is available: ${RELEASES_URL}`);
    output.line(style.grey(advice()));
    return 0;
  }
  output.line(`\n${style.pass("✓")} Regent ${CLI_VERSION} is up to date.`);
  return 0;
}
