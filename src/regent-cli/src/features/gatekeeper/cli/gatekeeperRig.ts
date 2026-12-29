// A made-up engine for the gatekeeper tests.
import type { Status } from "@features/gatekeeper/domain/status.ts";
import type { IRpcClient, RpcFailure } from "@shared/kernel/contracts.ts";
import { err, type Result } from "@shared/kernel/result.ts";
import type { GatekeeperIo } from "./gatekeeperCommand.ts";

export const status = (over: Partial<Status> = {}): Status => ({
  mode: "off",
  consent: false,
  kill_switch: false,
  backends: [
    {
      kind: "openrouter",
      model: "typesafe/jev-1.13",
      api_key_env: "GATEKEEPER_OPENROUTER_API_KEY",
      base_url: "",
      has_key: true,
      breaker: "closed",
    },
  ],
  spent_today_usd: 0,
  daily_budget_usd: 0.5,
  today: { decisions: 0, fallbacks: 0, p50_ms: null, p95_ms: null },
  warnings: [],
  consent_notice: "NOTICE: what leaves your machine",
  ...over,
});

type Call = { method: string; params: Record<string, unknown> };

export function rig(answers: Record<string, Result<unknown, RpcFailure>>, consentAnswer = false) {
  const calls: Call[] = [];
  const lines: string[] = [];
  const errors: string[] = [];
  const asked: string[] = [];
  const client = {
    call: async (method: string, params: Record<string, unknown> = {}) => {
      calls.push({ method, params });
      return answers[method] ?? err({ kind: "rpc", message: `unexpected ${method}` });
    },
    close: async () => undefined,
    onNotification: () => () => undefined,
  } as unknown as IRpcClient;
  const io: GatekeeperIo = {
    line: (s) => lines.push(s),
    error: (s) => errors.push(s),
    ask: async (q) => {
      asked.push(q);
      return consentAnswer;
    },
  };
  const sets = () => calls.filter((c) => c.method === "gatekeeper.set").map((c) => c.params);
  return { client, io, calls, lines, errors, asked, sets };
}
