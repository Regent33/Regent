// `regent providers list|add|remove|test|login|logout`: the multi-provider map
// (ADR-026). They ask the engine (providers.* RPC), but for `add`, which writes
// `providers.<name>` through its validated config write, the same path
// `regent config set` uses.
import { parseFlags } from "@app/cli/args.ts";
import { out, printError } from "@app/cli/runtime.ts";
import { explainConfigFailure, setConfigKeys } from "@features/inspect/cli/deaconConfig.ts";
import { CHATGPT, planCommand } from "@features/providers/cli/chatgptCommand.ts";
import { LOCAL_PROVIDERS } from "@features/setup/domain/providerKeys.ts";
import { regentHome } from "@shared/infrastructure/deacon/locate.ts";
import type { IRpcClient } from "@shared/kernel/contracts.ts";
import { style } from "@shared/ui/style.ts";
import { renderTable } from "@shared/ui/table.ts";

interface ProviderRow {
  name: string;
  kind: string;
  base_url: string | null;
  api_key_env: string;
  key_present: boolean;
  models: string[];
}

// ── Read surface (needs the deacon): list · test · remove ────────────────────────────
export async function providersCommand(client: IRpcClient, args: string[]): Promise<number> {
  const [sub = "list", ...rest] = args;
  switch (sub) {
    case "list":
      return list(client);
    case "test":
      return test(client, rest[0]);
    case "remove":
    case "rm":
      return remove(client, rest[0]);
    case "login":
    case "logout":
      if (rest[0] === CHATGPT) return planCommand(client, sub, rest.slice(1));
      printError(`usage: regent providers ${sub} ${CHATGPT} (the other providers take an API key)`);
      return 1;
    default:
      printError(`unknown providers subcommand: ${sub}`);
      out(
        "usage: regent providers [list | add <name> --kind <k> --key-env <ENV> --models a,b [--base-url url] | remove <name> | test <name|provider/model> | login chatgpt | logout chatgpt]",
      );
      return 1;
  }
}

/** A server you run needs none, whatever name is kept for one. */
const needsKey = (p: ProviderRow): boolean => p.api_key_env !== "" && !LOCAL_PROVIDERS.has(p.kind);

const keyState = (p: ProviderRow): string =>
  p.kind === CHATGPT
    ? "your plan"
    : p.key_present
      ? "✓"
      : needsKey(p)
        ? `✗ ${p.api_key_env}`
        : "not needed";

async function list(client: IRpcClient): Promise<number> {
  const res = await client.call<ProviderRow[]>("providers.list", {}, 15_000);
  if (!res.ok) {
    printError(res.error.message);
    return 1;
  }
  if (res.value.length === 0) {
    out(
      style.grey(
        "no providers yet: `regent setup` adds one, or regent providers add <name> --kind <k> --key-env <ENV> --models a,b",
      ),
    );
    return 0;
  }
  out(style.heading(`Providers: ${res.value.length}`));
  for (const line of renderTable(res.value, [
    { header: "NAME", get: (p) => p.name, paint: (c) => style.teal(c) },
    { header: "KIND", get: (p) => p.kind, paint: (c) => style.grey(c) },
    {
      header: "KEY",
      get: keyState,
      paint: (c, p) =>
        p.key_present ? style.pass(c) : needsKey(p) ? style.warn(c) : style.grey(c),
    },
    { header: "MODELS", get: (p) => p.models.join(", "), flex: true },
  ])) {
    out(line);
  }
  return 0;
}

async function test(client: IRpcClient, name: string | undefined): Promise<number> {
  if (!name) {
    printError("usage: regent providers test <name|provider/model>");
    return 1;
  }
  out(style.grey(`pinging ${name}…`));
  const res = await client.call<{ ok: boolean; model: string; error?: string }>(
    "providers.test",
    { name },
    30_000,
  );
  if (!res.ok) {
    printError(res.error.message);
    return 1;
  }
  if (res.value.ok) {
    out(`${style.pass("✓")} ${style.value(res.value.model)} responded`);
    return 0;
  }
  printError(`${res.value.model}: ${res.value.error ?? "no response"}`);
  return 1;
}

/** The engine refuses while a model that was picked runs there. */
async function remove(client: IRpcClient, name: string | undefined): Promise<number> {
  if (!name) {
    printError("usage: regent providers remove <name>");
    return 1;
  }
  const res = await client.call("providers.remove", { name }, 15_000);
  if (!res.ok) {
    printError(res.error.message);
    return 1;
  }
  out(`${style.pass("✓")} removed provider ${style.teal(name)}`);
  if (name === CHATGPT)
    out(style.grey(`Still signed in? \`regent providers logout ${CHATGPT}\` ends that.`));
  return 0;
}

// ── Write surface (edits config.yaml): add ──────────────────────────────────
const FLAGS = {
  kind: { type: "string", alias: "k" },
  "base-url": { type: "string" },
  "key-env": { type: "string" },
  models: { type: "string", alias: "m" },
} as const;

export function providersEditCommand(profile: string, args: string[]): number {
  const [sub = "", ...rest] = args;
  const { values, positionals } = parseFlags(rest, FLAGS);
  const name = positionals[0];
  if (!name) {
    printError(`usage: regent providers ${sub} <name> [flags]`);
    return 1;
  }
  // The name becomes one segment of a dotted config path, so a dot in it would
  // silently address a nested key instead of a provider called "a.b".
  if (name.includes(".")) {
    printError("a provider name cannot contain '.'");
    return 1;
  }

  if (sub === "add") {
    const kind = str(values.kind);
    const keyEnv = str(values["key-env"]);
    const models = str(values.models)
      .split(",")
      .map((s) => s.trim())
      .filter(Boolean);
    // The list of valid kinds is not repeated here: the deacon rejects an
    // unknown one and names every accepted value, so this stayed correct while
    // a hand-copied list here had already fallen ~18 kinds behind.
    if (!kind) {
      printError("--kind <k> is required (the wire protocol, e.g. openai)");
      return 1;
    }
    if (kind === CHATGPT) {
      printError(`a ChatGPT plan has no key: sign in with \`regent providers login ${CHATGPT}\``);
      return 1;
    }
    if (!keyEnv && !LOCAL_PROVIDERS.has(kind)) {
      printError("--key-env <NAME> is required: the name its API key is saved under");
      return 1;
    }
    if (models.length === 0) {
      printError("--models a,b,c is required (at least one model id)");
      return 1;
    }
    const entry: Record<string, unknown> = { kind, api_key_env: keyEnv, models };
    const baseUrl = str(values["base-url"]);
    if (baseUrl) entry.base_url = baseUrl;
    const r = setConfigKeys(regentHome(profile), [[`providers.${name}`, entry]]);
    if (r.status !== "ok") {
      printError(explainConfigFailure(r));
      return 1;
    }
    out(
      `${style.pass("✓")} added provider ${style.teal(name)} (${kind}, ${models.length} model(s))`,
    );
    out(style.grey("(from the next `regent` command on)"));
    return 0;
  }

  printError(`unknown providers subcommand: ${sub}`);
  return 1;
}

const str = (v: string | boolean | undefined): string => (typeof v === "string" ? v : "");
