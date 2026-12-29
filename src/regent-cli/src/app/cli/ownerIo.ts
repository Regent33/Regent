import type { RpcFailure } from "@shared/kernel/contracts.ts";
import { out, printError, withClient } from "./runtime.ts";

export interface OwnerIo {
  line(s: string): void;
  error(s: string): void;
  ask(question: string): Promise<boolean>;
  withClient: typeof withClient;
}

// Blocked hosts and remote tool metadata can originate outside the trust boundary.
export function terminalText(value: string): string {
  return value.replace(/[\p{Cc}\p{Cf}\p{Zl}\p{Zp}]/gu, "�");
}

export function engineError(error: RpcFailure): string {
  if (error.code === -32601) {
    const pinned = process.env.REGENT_DEACON_PATH;
    return `Regent's engine is older than this command. ${pinned ? `REGENT_DEACON_PATH picks this one: ${pinned}` : "Update Regent."}`;
  }
  return terminalText(error.message);
}

async function askOnTerminal(question: string): Promise<boolean> {
  if (!process.stdin.isTTY || !process.stderr.isTTY) return false;
  const { createInterface } = await import("node:readline/promises");
  const rl = createInterface({ input: process.stdin, output: process.stderr });
  try {
    return /^y(es)?$/i.test((await rl.question(`${question} [y/N] `)).trim());
  } finally {
    rl.close();
  }
}

export const ownerIo: OwnerIo = { line: out, error: printError, ask: askOnTerminal, withClient };
