import type { IRpcClient, RpcFailure } from "@shared/kernel/contracts.ts";
import { err, type Result } from "@shared/kernel/result.ts";
import type { OwnerIo } from "./ownerIo.ts";

// Drive a one-shot command at its RPC and terminal boundaries without starting an engine.
export function ownerHarness(answers: Record<string, Result<unknown, RpcFailure>>, yes = false) {
  const calls: [string, Record<string, unknown>][] = [];
  const lines: string[] = [];
  const errors: string[] = [];
  const prompts: string[] = [];
  const client: IRpcClient = {
    async call<T>(method: string, params = {}) {
      calls.push([method, params]);
      const reply = answers[method] ?? err({ kind: "rpc", message: "unexpected request" });
      return reply as Result<T, RpcFailure>;
    },
    onNotification: () => () => undefined,
    close: async () => {},
  };
  const io: OwnerIo = {
    withClient: (_, run) => run(client),
    line: (s) => lines.push(s),
    error: (s) => errors.push(s),
    ask: async (q) => {
      prompts.push(q);
      return yes;
    },
  };
  return { io, calls, lines, errors, prompts };
}
