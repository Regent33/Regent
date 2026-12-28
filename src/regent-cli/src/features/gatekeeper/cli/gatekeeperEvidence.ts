// `regent gatekeeper ledger | why | label | report`: Phase 2's evidence
// (plan §15.1, step 2.5). What Jev answered and what Regent would have done,
// never the words that were sent.
import type { IRpcClient } from "@shared/kernel/contracts.ts";

export interface EvidenceIo {
  line(s: string): void;
  error(s: string): void;
}

interface Answer {
  type: string;
  noul?: number;
  choice?: string;
  confidence?: number;
}

export interface Decision {
  id: number;
  ts: number;
  kind: string;
  mode: string;
  version: string;
  action: string | null;
  fallback: string | null;
  latency_ms: number;
  cost_usd: number;
  answers: Record<string, Answer> | null;
  label: { verdict?: string } | null;
  label_source: string | null;
}

const when = (ts: number) => new Date(ts * 1000).toISOString().slice(5, 16).replace("T", " ");

export function decisionLine(d: Decision): string {
  const outcome = d.fallback ? `fell back (${d.fallback})` : `would do ${d.action ?? "none"}`;
  const label = d.label?.verdict ? `  · ${d.label.verdict} (${d.label_source})` : "";
  return `#${d.id}  ${when(d.ts)}  ${d.kind}  ${outcome}  ${d.latency_ms} ms${label}`;
}

function answerLine(id: string, a: Answer): string {
  if (a.type === "noul") return `  ${id.padEnd(16)} ${(a.noul ?? 0).toFixed(2)}`;
  return `  ${id.padEnd(16)} ${a.choice} (${(a.confidence ?? 0).toFixed(2)})`;
}

/** `gatekeeper.report`'s shape (deacon `gatekeeper_report.rs`). */
export interface Report {
  kind: string;
  days: number;
  decisions: number;
  answered: number;
  fallbacks: Record<string, number>;
  latency_ms: { p50: number | null; p95: number | null };
  would_do: Record<string, number>;
  labelled: number;
  accuracy: {
    all: number | null;
    needs_tools: number | null;
    groups: number | null;
    lookup: number | null;
  };
  spent_usd: number;
  enough_to_judge: boolean;
}

const pct = (v: unknown) => (typeof v === "number" ? `${Math.round(v * 100)}%` : "-");

export function reportLines(r: Report): string[] {
  const would =
    Object.entries(r.would_do ?? {})
      .map(([k, n]) => `${k} ${n}`)
      .join(" · ") || "nothing yet";
  const fell =
    Object.entries(r.fallbacks ?? {})
      .map(([k, n]) => `${k} ${n}`)
      .join(" · ") || "none";
  const a = r.accuracy;
  return [
    `${r.kind}, last ${r.days} days: ${r.decisions} decisions, ${r.answered} answered`,
    `  latency    p50 ${r.latency_ms.p50 ?? "-"} ms · p95 ${r.latency_ms.p95 ?? "-"} ms`,
    `  fell back  ${fell}`,
    `  would do   ${would}`,
    `  right      ${pct(a.all)} overall (needs tools ${pct(a.needs_tools)} · groups ${pct(a.groups)} · lookup ${pct(a.lookup)}), ${r.labelled} labelled`,
    `  spent      $${Number(r.spent_usd ?? 0).toFixed(4)}`,
    r.enough_to_judge
      ? "  enough labelled turns to judge each action"
      : `  ${r.labelled} of 100 labelled turns needed before anything can act`,
  ];
}

async function ask<T>(
  client: IRpcClient,
  io: EvidenceIo,
  method: string,
  params: object,
): Promise<T | null> {
  const res = await client.call<T>(method, params as Record<string, unknown>, 15_000);
  if (!res.ok) {
    io.error(res.error.message);
    return null;
  }
  return res.value;
}

export async function ledger(
  client: IRpcClient,
  io: EvidenceIo,
  last: number,
  kind?: string,
): Promise<number> {
  const v = await ask<{ decisions: Decision[] }>(client, io, "gatekeeper.ledger", {
    limit: last,
    ...(kind ? { kind } : {}),
  });
  if (!v) return 1;
  if (v.decisions.length === 0) io.line("no decisions yet");
  for (const d of v.decisions) io.line(decisionLine(d));
  return 0;
}

export async function why(client: IRpcClient, io: EvidenceIo): Promise<number> {
  const v = await ask<{ decision: Decision | null }>(client, io, "gatekeeper.why", {});
  if (!v) return 1;
  if (!v.decision) {
    io.line("no decisions yet");
    return 0;
  }
  io.line(decisionLine(v.decision));
  for (const [id, a] of Object.entries(v.decision.answers ?? {})) io.line(answerLine(id, a));
  return 0;
}

export async function label(
  client: IRpcClient,
  io: EvidenceIo,
  id: number,
  verdict: string,
): Promise<number> {
  const v = await ask<{ labelled: boolean }>(client, io, "gatekeeper.label", { id, verdict });
  if (!v) return 1;
  io.line(v.labelled ? `#${id} marked ${verdict}` : `no decision #${id}`);
  return v.labelled ? 0 : 1;
}

export async function report(client: IRpcClient, io: EvidenceIo, days: number): Promise<number> {
  const v = await ask<Report>(client, io, "gatekeeper.report", { days });
  if (!v) return 1;
  for (const l of reportLines(v)) io.line(l);
  return 0;
}
