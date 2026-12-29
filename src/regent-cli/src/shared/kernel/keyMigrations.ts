// The deacon's `keys.migrations` reply: keys stored under a generic var that a
// provider used to fall back to (A5). Names only, never values. Shared by
// `regent doctor` (which reports them) and `regent keys move` (which moves one).

export interface KeyMigration {
  readonly from: string;
  readonly to: string;
  readonly provider: string;
  readonly reason: string;
  /** Moving also points the provider at `to`; setting `to` alone leaves it reading `from`. */
  readonly rebind: boolean;
}

/** Defensive read of the deacon's reply (same rules as Desktop's `parseMigrations`). */
export function parseKeyMigrations(value: unknown): KeyMigration[] {
  if (!Array.isArray(value)) return [];
  const rows: KeyMigration[] = [];
  for (const item of value) {
    if (typeof item !== "object" || item === null) continue;
    const v = item as Record<string, unknown>;
    if (typeof v.from !== "string" || typeof v.to !== "string") continue;
    const provider = typeof v.provider === "string" ? v.provider : v.to;
    const reason =
      typeof v.reason === "string" ? v.reason : `${provider}: move ${v.from} to ${v.to}`;
    rows.push({ from: v.from, to: v.to, provider, reason, rebind: v.rebind === true });
  }
  return rows;
}
