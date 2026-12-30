// `regent doctor`'s view of keys stored under a generic var (A5). Pure: it reads
// the deacon's `keys.migrations` (var names only, never values) and says, one
// line per entry, what to move. Nothing moves without the owner: the app's
// Settings -> API keys has a Move button, and `regent keys move` is the same Move.
import type { KeyMigration } from "@shared/kernel/keyMigrations.ts";

export { type KeyMigration, parseKeyMigrations } from "@shared/kernel/keyMigrations.ts";

export interface KeyMigrationCheck {
  readonly severity: "warn";
  readonly detail: string;
}

export function keyMigrationChecks(entries: readonly KeyMigration[]): KeyMigrationCheck[] {
  // A rebind row needs the Move: `regent keys set` alone leaves the provider bound
  // to the generic var, still sending it another provider's key (B2).
  return entries.map((entry) => ({
    severity: "warn",
    detail: entry.rebind
      ? `${entry.reason} (\`regent keys move ${entry.from} ${entry.to}\`)`
      : `${entry.reason} (\`regent keys set ${entry.to} --stdin\`)`,
  }));
}
