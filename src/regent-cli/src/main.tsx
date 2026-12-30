#!/usr/bin/env bun
// Entry point: hand the argv to the command router and exit with its code.
import "@shared/ui/tokens/theme.ts"; // before Ink: it decides about colours
import { keepCrash } from "@app/cli/crashLog.ts";
import { EXIT } from "@app/cli/exit.ts";
import { runCli } from "@app/cli/router.ts";
import { exitCode, printError } from "@app/cli/runtime.ts";
import { regentHome } from "@shared/infrastructure/deacon/locate.ts";

// `regent ask … | head` closes the pipe: nobody listens, so there is nothing to say.
process.stdout.on("error", (error: NodeJS.ErrnoException) => {
  if (error.code === "EPIPE") process.exit(EXIT.ok);
  throw error;
});

// Left to Bun, an error nobody expected prints a page of our own source.
const code = await runCli(process.argv.slice(2)).catch((error: unknown) => {
  printError(`Regent had to stop: ${error instanceof Error ? error.message : String(error)}`);
  keepCrash(regentHome(""), error);
  if (process.env.REGENT_LOG && error instanceof Error) process.stderr.write(`${error.stack}\n`);
  return EXIT.failure;
});
// A pipe takes 64 KB at a time on Linux and macOS, and exiting drops the rest:
// first let everything printed leave. (Bun calls back at once for an empty write.)
if (!process.stdout.isTTY) await new Promise<void>((left) => process.stdout.end(() => left()));
process.exit(exitCode(code));
