// CLI runtime helpers shared by the one-shot subcommands.
import { EXIT } from "@app/cli/exit.ts";
import { buildContainer } from "@app/di/container.ts";
import type { IRpcClient } from "@shared/kernel/contracts.ts";
import { style } from "@shared/ui/style.ts";

/** Print a line to stdout. */
export const out = (s: string): void => {
  process.stdout.write(`${s}\n`);
};

/** `--json`: the whole answer as one document on stdout. */
export function printJson(value: unknown): number {
  out(JSON.stringify(value, null, 2));
  return EXIT.ok;
}

/** Print a line to stderr — diagnostics and usage never belong on stdout. */
export const err = (s: string): void => {
  process.stderr.write(`${s}\n`);
};

/** Whether the last error said how the command is used. */
let wrongUse = false;

/** Print an error to stderr. */
export function printError(message: string): void {
  wrongUse = /^(usage: |unknown (option|command|subcommand|\w+ subcommand)\b)/.test(message);
  process.stderr.write(`${style.fail("✗")} ${message}\n`);
}

/** The code a run ends with: a command used wrongly is `usage`, not `failure`.
 * Here once, instead of in each command that prints its usage. */
export const exitCode = (code: number): number =>
  code === EXIT.failure && wrongUse ? EXIT.usage : code;

/**
 * Spawn the deacon, health-check it, run `fn`, and always close. The health
 * check is the only RPC safe to replay if the child dies after its initial
 * candidate probe; arbitrary command replay could duplicate side effects.
 */
export async function withClient(
  profile: string,
  fn: (client: IRpcClient) => Promise<number>,
): Promise<number> {
  const deps = await buildContainer(profile);
  if (!deps.ok) {
    printError(deps.error.message);
    return 1;
  }
  const { client } = deps.value;
  const health = await client.call("health", {}, 10_000);
  if (!health.ok) {
    printError(`Regent's engine doesn't answer: ${health.error.message}`);
    await client.close();
    return 1;
  }
  try {
    return await fn(client);
  } finally {
    await client.close();
  }
}
