// Which one somebody means: ids have 36 letters, and nobody types those.
import { err, printError } from "@app/cli/runtime.ts";

export interface Named {
  readonly id: string;
  readonly name?: string | null | undefined;
}

/** The rows `typed` can mean: its id, else its name, else the start of its id,
 * with or without what every id begins with (`job_`). */
export function matching<T extends Named>(rows: readonly T[], typed: string): T[] {
  const whole = rows.filter((r) => r.id === typed);
  if (whole.length > 0) return whole;
  const name = typed.trim().toLowerCase();
  const named = rows.filter((r) => r.name?.toLowerCase() === name);
  if (named.length > 0) return named;
  const own = (id: string) => id.slice(id.indexOf("_") + 1);
  return rows.filter(
    (r) =>
      (own(r.id).startsWith(name) && name.length >= 2) ||
      (r.id.startsWith(name) && name.length >= r.id.length - own(r.id).length + 2),
  );
}

/** The id `typed` stands for. Several, or only the start of a name: it says so,
 * and it is undefined.
 * None: `typed` itself, for the engine to answer about. */
export function idOf(rows: readonly Named[], typed: string): string | undefined {
  const found = matching(rows, typed);
  const like = rows.find((r) => r.name?.toLowerCase().startsWith(typed.trim().toLowerCase()));
  if (found.length === 0 && like) {
    printError(`nothing is called "${typed}". Did you mean "${like.name}"?`);
    return undefined;
  }
  if (found.length < 2) return found[0]?.id ?? typed;
  printError(`"${typed}" can mean ${found.length} of them. Use the id of the one you want:`);
  for (const { id, name } of found) err(`  ${id}  ${name ?? ""}`);
  return undefined;
}
