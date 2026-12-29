// `regent update --rollback`: make the version before this one active again. It
// only changes which version starts. No program, setting or chat is touched.
import { existsSync } from "node:fs";
import { join } from "node:path";
import { backupsOf, storeSchema } from "../data/backups.ts";
import { findInstall, folderOf, history, switchTo, takeLock } from "../data/install.ts";
import { UpdateProblem } from "../domain/problem.ts";
import type { UpdateContext } from "./context.ts";

export async function rollBack(ctx: UpdateContext): Promise<void> {
  const place = findInstall(ctx.where);
  const earlier = () => {
    const [, ...older] = history(place);
    const at = older.findIndex((entry) => existsSync(folderOf(place, entry)));
    if (at >= 0) return older.slice(at);
    throw new UpdateProblem(
      "find the version before",
      "there is no earlier version to go back to",
      "Nothing to do: this is the oldest version on this computer.",
    );
  };
  earlier(); // before the lock, which makes the versions folder
  const unlock = takeLock(place.versions);
  try {
    const entries = earlier();
    const folder = folderOf(place, entries[0] ?? "");
    const { version, storeSchema: reads } = await ctx.programs.inspect(folder);
    for (const home of ctx.homes) {
      const problem = ctx.programs.configProblem(folder, home);
      if (problem !== null) {
        throw new UpdateProblem(
          "read your settings",
          `Regent ${version} can't read ${join(home, "config.yaml")}: ${problem}`,
          `${savedCopy(home, "config.yaml")} Repair or replace that file, then try again.`,
        );
      }
      const schema = storeSchema(home);
      if (schema !== null && (reads === null || schema > reads)) {
        throw new UpdateProblem(
          "check your database",
          `${join(home, "state.db")} has format ${schema}, and Regent ${version} knows ${reads ?? "no number"}`,
          `${savedCopy(home, "state.db")} Chats since then are only in the newer file. To go back ` +
            `anyway: close Regent, move state.db, state.db-wal and state.db-shm out of ${home}, ` +
            "copy the saved state.db there, then try again.",
        );
      }
    }
    switchTo(place, entries);
    ctx.line(`✓ The next \`regent\` you start is Regent ${version} again. Nothing was deleted.`);
  } finally {
    unlock();
  }
}

function savedCopy(home: string, name: string): string {
  const copy = backupsOf(home).findLast((folder) => existsSync(join(folder, name)));
  return copy ? `The copy from before the update is in ${copy}.` : "There is no saved copy.";
}
