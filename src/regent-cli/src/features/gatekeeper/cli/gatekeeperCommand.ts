// `regent gatekeeper` — the Gatekeeper layer (ADR-047) from the terminal:
// status, a canned connection test, a latency bench, and the owner's
// settings. Every write goes through `gatekeeper.set`, which validates the
// whole section; turning it on shows the deacon's consent notice first and
// asks a person (no flag skips it), because shadow sends data exactly as on
// does.
import { parseFlags, unknownFlags } from "@app/cli/args.ts";
import { EXIT } from "@app/cli/exit.ts";
import { out, printError } from "@app/cli/runtime.ts";
import {
  type BenchRow,
  type Status,
  staysHere,
  type TestResult,
} from "@features/gatekeeper/domain/status.ts";
import type { IRpcClient } from "@shared/kernel/contracts.ts";
import { label, ledger, report, why } from "./gatekeeperEvidence.ts";
import { renderBench, renderStatus, renderTest } from "./gatekeeperRender.ts";

export interface GatekeeperIo {
  line(s: string): void;
  error(s: string): void;
  /** Yes/no from the owner. Must answer false when nobody can be asked. */
  ask(question: string): Promise<boolean>;
}

async function askOnTerminal(question: string): Promise<boolean> {
  if (!process.stdin.isTTY) return false;
  const { createInterface } = await import("node:readline/promises");
  const rl = createInterface({ input: process.stdin, output: process.stdout });
  try {
    return /^y(es)?$/i.test((await rl.question(`${question} [y/N] `)).trim());
  } finally {
    rl.close();
  }
}

const defaultIo: GatekeeperIo = { line: out, error: printError, ask: askOnTerminal };

const USAGE = `usage: regent gatekeeper [status]
       regent gatekeeper on | shadow | off    (shadow: ask and record, change nothing)
       regent gatekeeper test [--backend openrouter|typesafe|local]
       regent gatekeeper bench [--n 200] [--backend openrouter|typesafe|local]
       regent gatekeeper backend <openrouter|typesafe|local> [--standby <other>|none]    (local: a model on this computer)
       regent gatekeeper local [model]    (run it on this computer: Ollama, LM Studio…)
       regent gatekeeper model <backend> <model-id>
       regent gatekeeper base-url <backend> <https-url|default>
       regent gatekeeper budget --daily <usd>
       regent gatekeeper calls on|off    (Butler and Regent anywhere)
       regent gatekeeper ledger [--last 20] [--kind turn_setup]
       regent gatekeeper why
       regent gatekeeper label <id> correct|wrong
       regent gatekeeper report [--days 7]`;

const SPEC = {
  backend: { type: "string" },
  n: { type: "string" },
  standby: { type: "string" },
  daily: { type: "string" },
  last: { type: "string" },
  kind: { type: "string" },
  days: { type: "string" },
} as const;

export async function gatekeeperCommand(
  client: IRpcClient,
  args: readonly string[],
  io: GatekeeperIo = defaultIo,
): Promise<number> {
  const bad = unknownFlags(args, SPEC);
  if (bad.length > 0) {
    io.error(`unknown option: ${bad.join(" ")}\n${USAGE}`);
    return EXIT.usage;
  }
  const { values, positionals } = parseFlags(args, SPEC);
  const [sub = "status", a, b] = positionals;
  const str = (v: string | boolean | undefined) => (typeof v === "string" ? v : undefined);
  const set = (params: Record<string, unknown>) => apply(client, io, params);
  switch (sub) {
    case "status":
      return status(client, io);
    case "off":
      return set({ mode: "off" });
    case "on":
    case "shadow":
      return enable(client, io, sub);
    case "test":
      return probe(client, io, str(values.backend));
    case "bench":
      return bench(client, io, str(values.backend), Number(str(values.n) ?? 200));
    case "backend":
      if (!a) break;
      return set({ primary: a, ...(str(values.standby) ? { standby: str(values.standby) } : {}) });
    case "local":
      return local(client, io, a);
    case "model":
      if (!a || !b) break;
      return set({ model: { backend: a, value: b } });
    case "base-url":
      if (!a || !b) break;
      return set({ base_url: { backend: a, value: b } });
    case "calls":
      // Voice calls (Butler, Regent anywhere) ask Jev too, in the mode set.
      if (a !== "on" && a !== "off") break;
      return set({ turn_setup_calls: a === "on" });
    case "ledger":
      return ledger(client, io, Number(str(values.last) ?? 20), str(values.kind));
    case "why":
      return why(client, io);
    case "label":
      if (!a || !/^\d+$/.test(a) || (b !== "correct" && b !== "wrong")) break;
      return label(client, io, Number(a), b);
    case "report":
      return report(client, io, Number(str(values.days) ?? 7));
    case "budget": {
      const daily = Number(str(values.daily));
      if (!Number.isFinite(daily)) break;
      return set({ daily_budget_usd: daily });
    }
  }
  io.error(USAGE);
  return EXIT.usage;
}

async function status(client: IRpcClient, io: GatekeeperIo): Promise<number> {
  const res = await client.call<Status>("gatekeeper.status", {}, 15_000);
  if (!res.ok) {
    io.error(res.error.message);
    return 1;
  }
  for (const line of renderStatus(res.value)) io.line(line);
  return 0;
}

async function apply(
  client: IRpcClient,
  io: GatekeeperIo,
  params: Record<string, unknown>,
): Promise<number> {
  const res = await client.call("gatekeeper.set", params, 15_000);
  if (!res.ok) {
    io.error(res.error.message);
    return 1;
  }
  // The status that follows carries any warnings; printing them here too
  // said everything twice.
  return status(client, io);
}

/** One step to a model on this computer: `local <model>`, or `local` with one
 * installed. With several, it lists them. */
async function local(client: IRpcClient, io: GatekeeperIo, model?: string): Promise<number> {
  // Nothing goes online from here on, so this needs no consent.
  const set = await client.call("gatekeeper.set", { primary: "local", standby: "none" }, 15_000);
  if (!set.ok) {
    io.error(set.error.message);
    return 1;
  }
  const now = await client.call<Status>("gatekeeper.status", {}, 15_000);
  const route = now.ok ? now.value.backends[0] : undefined;
  const has = route?.model_options ?? [];
  const pick = model ?? (route?.model ? undefined : has.length === 1 ? has[0] : undefined);
  if (pick) return apply(client, io, { model: { backend: "local", value: pick } });
  if (has.length > 1) io.line(`On this computer: ${has.join(", ")}`);
  return status(client, io);
}

async function enable(
  client: IRpcClient,
  io: GatekeeperIo,
  mode: "on" | "shadow",
): Promise<number> {
  const cur = await client.call<Status>("gatekeeper.status", {}, 15_000);
  if (!cur.ok) {
    io.error(cur.error.message);
    return 1;
  }
  // With a model on this computer nothing leaves it: nothing to agree to, and
  // no yes is written down that an online route could use later.
  if (cur.value.consent || staysHere(cur.value)) return apply(client, io, { mode });
  // Consent is a person answering, never a flag: a script or an agent's
  // shell must not be able to turn on cloud egress unseen.
  io.line(cur.value.consent_notice);
  if (!(await io.ask(`Turn the Gatekeeper layer to ${mode}?`))) {
    io.error("not changed: this needs your yes. Run it in a terminal and answer y");
    return 1;
  }
  return apply(client, io, { mode, consent: true });
}

async function probe(client: IRpcClient, io: GatekeeperIo, backend?: string): Promise<number> {
  const res = await client.call<TestResult>("gatekeeper.test", backend ? { backend } : {}, 20_000);
  if (!res.ok) {
    io.error(res.error.message);
    return 1;
  }
  for (const line of renderTest(res.value)) io.line(line);
  return res.value.ok ? 0 : 1;
}

async function bench(
  client: IRpcClient,
  io: GatekeeperIo,
  backend: string | undefined,
  n: number,
): Promise<number> {
  if (!Number.isInteger(n) || n < 1 || n > 200) {
    io.error("--n must be a whole number from 1 to 200");
    return EXIT.usage;
  }
  // Worst case every call waits its full 8 s probe deadline, on two routes.
  const timeout = n * 2 * 8_000 + 15_000;
  const res = await client.call<{ n: number; backends: BenchRow[] }>(
    "gatekeeper.bench",
    { n, ...(backend ? { backend } : {}) },
    timeout,
  );
  if (!res.ok) {
    io.error(res.error.message);
    return 1;
  }
  for (const line of renderBench(res.value.n, res.value.backends)) io.line(line);
  return 0;
}
