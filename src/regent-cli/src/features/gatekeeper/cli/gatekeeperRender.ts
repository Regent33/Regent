// What `regent gatekeeper` prints: status, a connection test, a bench. Pure
// string building over the deacon's gatekeeper.* payloads, so it is testable
// without a deacon.
import {
  type Backend,
  type BenchRow,
  type Status,
  staysHere,
  type TestResult,
} from "@features/gatekeeper/domain/status.ts";
import { style } from "@shared/ui/style.ts";

const usd = (v: number): string => (v === 0 ? "$0" : `$${v < 0.01 ? v.toFixed(6) : v.toFixed(2)}`);
const count = (n: number, noun: string): string => `${n} ${noun}${n === 1 ? "" : "s"}`;

/** What to do about each fallback reason the deacon reports. */
const HINTS: Record<string, string> = {
  no_key:
    "no Jev key set. Save one with `regent keys set TYPESAFE_API_KEY --stdin` (or GATEKEEPER_OPENROUTER_API_KEY; OPENROUTER_API_KEY also works). For a model on this computer, `regent gatekeeper local`",
  breaker: "every route is paused after recent failures. Try again in a minute",
  busy: "Jev asked Regent to slow down (rate limit or overload). Try again shortly",
  timeout: "no answer within the deadline",
  budget:
    "today's Gatekeeper budget is spent. Raise it with `regent gatekeeper budget --daily <usd>`",
  rate_limit: "Regent's own per-minute limit for the layer was reached",
  off: "REGENT_GATEKEEPER=off is set",
};
const ms = (v: number | null | undefined): string => (v == null ? "-" : `${v} ms`);
const pad = (s: string): string => `  ${s.padEnd(12)}`;

/** What a model on this computer still needs, or that it is ready. */
function localState(b: Backend): string {
  if (b.running === false) return style.warn("no model server answers (start Ollama or LM Studio)");
  const names = b.model_options ?? [];
  if (names.length === 0) return style.warn("no models yet (`ollama pull qwen3:1.7b`)");
  if (b.model) return "ready";
  return style.warn(`pick one: regent gatekeeper local ${names.slice(0, 3).join(" | ")}`);
}

function backendLine(b: Backend): string {
  const key = b.has_key ? "key set" : style.warn(`no key (${b.api_key_env})`);
  const host = b.base_url ? ` · ${b.base_url}` : "";
  const breaker =
    b.breaker && b.breaker !== "closed" ? ` · ${style.warn(`breaker ${b.breaker}`)}` : "";
  if (b.kind === "local") {
    return `this computer · ${b.model || "no model"} · ${localState(b)}${host}${breaker}`;
  }
  return `${b.kind} · ${b.model} · ${key}${host}${breaker}`;
}

const DOES: Record<Status["mode"], string> = {
  off: "nothing is sent to Jev",
  shadow: "Jev is asked and its answers are recorded; Regent works as before",
  on: "a tool Jev says a question needs is loaded at once; Regent never waits for Jev",
};

export function renderStatus(s: Status): string[] {
  const lines = [style.heading("Gatekeeper layer")];
  const mode = s.mode === "off" ? "off" : style.value(s.mode);
  const consent = `consent ${s.consent ? "given" : "not given"}`;
  lines.push(`${pad("mode")}${mode} · ${staysHere(s) ? "nothing leaves this computer" : consent}`);
  lines.push(`${pad("")}${style.grey(DOES[s.mode])}`);
  const calls = s.decisions?.turn_setup?.calls === true;
  const now = calls ? (s.mode === "off" ? "on once the layer is" : style.value("on")) : "off";
  const flip = calls ? "off" : "on";
  lines.push(
    `${pad("calls")}Butler and Regent anywhere: ${now} · ${style.grey(`turn ${flip} with \`regent gatekeeper calls ${flip}\``)}`,
  );
  if (s.kill_switch)
    lines.push(`${pad("")}${style.warn("REGENT_GATEKEEPER=off: every decision falls back")}`);
  const [primary, standby] = s.backends;
  lines.push(`${pad("primary")}${primary ? backendLine(primary) : style.warn("none")}`);
  lines.push(`${pad("standby")}${standby ? backendLine(standby) : style.grey("none")}`);
  if (!s.backends.some((b) => b.kind === "local")) {
    lines.push(
      `${pad("")}${style.grey("a model on this computer instead: `regent gatekeeper local`")}`,
    );
  }
  const t = s.today;
  lines.push(
    `${pad("today")}${count(t.decisions, "decision")} · ${count(t.fallbacks, "fallback")} · ${usd(s.spent_today_usd)} of ${usd(s.daily_budget_usd)} · p50 ${ms(t.p50_ms)} · p95 ${ms(t.p95_ms)}`,
  );
  if (s.model_drift) {
    lines.push(
      `${pad("")}${style.warn(`answered by ${s.model_drift}, not the pinned model. Recalibrate`)}`,
    );
  }
  for (const w of s.warnings) lines.push(`${pad("")}${style.warn(w)}`);
  return lines;
}

export function renderTest(r: TestResult): string[] {
  if (!r.ok) {
    const reason = r.reason ?? "error";
    const why = HINTS[reason] ?? (r.detail ? `${reason} (${r.detail})` : reason);
    return [`${style.warn("✗")} test failed: ${why}`];
  }
  return [
    `✓ ${r.backend} answered as ${r.model_answered} in ${ms(r.latency_ms)} · ${usd(r.cost_usd ?? 0)}`,
  ];
}

export function renderBench(n: number, rows: readonly BenchRow[]): string[] {
  const lines = [style.heading(`Gatekeeper bench · ${n} canned calls per route`)];
  for (const r of rows) {
    const failed = Object.entries(r.failures)
      .map(([reason, count]) => `${count} ${reason}`)
      .join(", ");
    lines.push(
      `${pad(r.backend)}${r.ok}/${r.calls} ok · p50 ${ms(r.p50_ms)} · p95 ${ms(r.p95_ms)} · ${usd(r.cost_usd)}${failed ? ` · ${style.warn(failed)}` : ""}`,
    );
    if (r.model_answered) lines.push(`${pad("")}${style.grey(`answered by ${r.model_answered}`)}`);
  }
  return lines;
}
