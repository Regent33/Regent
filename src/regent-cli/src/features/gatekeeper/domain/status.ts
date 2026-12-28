// The deacon's gatekeeper.* payloads as the CLI reads them (status, test,
// bench). One definition for the command and for `regent doctor`.

export interface Backend {
  readonly kind: string;
  readonly model: string;
  /** Empty for a model on this computer (`local`). */
  readonly api_key_env: string;
  readonly base_url: string;
  readonly has_key: boolean;
  readonly breaker?: string | null;
  /** `local` only: the models installed there, and whether a server answers. */
  readonly model_options?: readonly string[];
  readonly running?: boolean;
}

export interface Status {
  readonly mode: "off" | "shadow" | "on";
  /** Each decision's own switch; absent from an older deacon. */
  readonly decisions?: { readonly turn_setup?: { readonly calls?: boolean } };
  readonly consent: boolean;
  readonly kill_switch: boolean;
  readonly backends: readonly Backend[];
  readonly spent_today_usd: number;
  readonly daily_budget_usd: number;
  readonly model_drift?: string | null;
  readonly today: {
    decisions: number;
    fallbacks: number;
    p50_ms?: number | null;
    p95_ms?: number | null;
  };
  readonly warnings: readonly string[];
  /** Why the `gatekeeper:` section failed validation (the layer then runs off). */
  readonly invalid?: string | null;
  readonly consent_notice: string;
}

/** Every route is on this computer: nothing leaves it, nothing to agree to. */
export const staysHere = (s: Status): boolean =>
  s.backends.length > 0 && s.backends.every((b) => b.kind === "local");

export interface TestResult {
  readonly ok: boolean;
  readonly backend?: string;
  readonly model_answered?: string;
  readonly latency_ms?: number;
  readonly cost_usd?: number;
  readonly reason?: string;
  readonly detail?: string | null;
}

export interface BenchRow {
  readonly backend: string;
  readonly calls: number;
  readonly ok: number;
  readonly failures: Record<string, number>;
  readonly model_answered?: string | null;
  readonly p50_ms?: number | null;
  readonly p95_ms?: number | null;
  readonly cost_usd: number;
}
