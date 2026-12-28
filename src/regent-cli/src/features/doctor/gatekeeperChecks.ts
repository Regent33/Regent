// `regent doctor`'s view of the Gatekeeper layer (plan §12.4). Pure: it reads
// the deacon's gatekeeper.status and says what is wrong and how to fix it.
// Off is fine (it is opt-in); everything else only matters once it is on.
import { type Status, staysHere } from "@features/gatekeeper/domain/status.ts";

export interface GkCheck {
  readonly severity: "ok" | "warn" | "fail";
  readonly detail: string;
}

export function gatekeeperChecks(s: Status): GkCheck[] {
  // A section that fails validation runs off, but it is not the owner's "off".
  // (A mode without consent can only be that: the deacon refuses to run it.)
  if (s.invalid) {
    return [
      {
        severity: "fail",
        detail: `the gatekeeper section in config.yaml is invalid (${s.invalid}), so the layer is off. Fix it, or run \`regent config unset gatekeeper\``,
      },
    ];
  }
  if (s.mode === "off") {
    return [{ severity: "ok", detail: "off (opt-in: `regent gatekeeper shadow`)" }];
  }
  const agreed = staysHere(s) ? "nothing leaves this computer" : "consent given";
  const out: GkCheck[] = [{ severity: "ok", detail: `${s.mode} · ${agreed}` }];
  const warn = (detail: string) => out.push({ severity: "warn", detail });
  if (s.kill_switch) warn("REGENT_GATEKEEPER=off overrides the config: every decision falls back");
  const [primary] = s.backends;
  const local = s.backends.find((b) => b.kind === "local");
  if (local?.running === false) {
    warn("no model server answers on this computer: start Ollama or LM Studio");
  }
  if (staysHere(s) && !local?.has_key) {
    out.push({
      severity: "fail",
      detail: "no model picked: `regent gatekeeper model local <name>`",
    });
  } else if (!s.backends.some((b) => b.has_key)) {
    out.push({
      severity: "fail",
      detail:
        "no key for any route: `regent keys set TYPESAFE_API_KEY --stdin` (or OPENROUTER_API_KEY)",
    });
  } else if (primary && !primary.has_key) {
    warn(`primary ${primary.kind} has no key; the standby answers alone`);
  }
  for (const b of s.backends) {
    if (b.base_url) warn(`${b.kind} sends to a custom host: ${b.base_url}`);
    if (b.breaker === "open") warn(`${b.kind} is paused after recent failures`);
  }
  for (const w of s.warnings) warn(w);
  if (s.model_drift) warn(`answered by ${s.model_drift}, not the pinned model. Recalibrate`);
  if (s.spent_today_usd >= s.daily_budget_usd) {
    warn(`today's budget ($${s.daily_budget_usd}) is spent: falling back until tomorrow`);
  }
  return out;
}
