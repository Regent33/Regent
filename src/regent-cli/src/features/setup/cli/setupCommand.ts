// `regent setup` — first-time (and re-run) configuration: provider + model +
// API key. Secrets go to $REGENT_HOME/.env (owner-only, atomic write); provider/
// model are merged into config.yaml (preserving other keys, so re-running setup
// to switch provider actually takes effect).
//
// Two flows, one persistence path (domain/writeSetup.ts):
// - interactive TTY with no flags → the Ink wizard (arrow-key pickers fed by
//   the deacon's providers.catalog; falls back to the linear prompts if the
//   deacon can't be reached);
// - flags given or non-TTY → the linear prompt flow below (scriptable).
import { mkdirSync, readFileSync } from "node:fs";
import { type FlagSpec, parseFlags, unknownFlags } from "@app/cli/args.ts";
import { out, printError } from "@app/cli/runtime.ts";
import { explainConfigFailure } from "@features/inspect/cli/deaconConfig.ts";
import { localModels, serverAddress } from "@features/setup/domain/catalog.ts";
import { RECOMMENDED } from "@features/setup/domain/choices.ts";
import { markSetupDone } from "@features/setup/domain/firstRun.ts";
import { whyNot } from "@features/setup/domain/ownFolder.ts";
import { GENERIC_KEY_VAR, LOCAL_PROVIDERS } from "@features/setup/domain/providerKeys.ts";
import {
  keyVarFor,
  selectSetupKey,
  shellKeyVerdict,
  writeConfig,
  writeEnv,
} from "@features/setup/domain/writeSetup.ts";
import { regentHome } from "@shared/infrastructure/deacon/locate.ts";
import { style } from "@shared/ui/style.ts";
import { banner, section, shellKeyRefusal, showServer, summary } from "./setupOutput.ts";

// Mirrors ProviderKind::ALL in the deacon. `ollama` is the local daemon and
// `ollama-cloud` the hosted service: same wire protocol, different endpoint and
// a key, so they are two providers here exactly as they are two kinds there.
const PROVIDERS = [
  ...["anthropic", "openai", "openrouter", "groq", "deepseek", "together"],
  ...["mistral", "xai", "gemini", "moonshot", "zhipu", "dashscope"],
  ...["fireworks", "cerebras", "perplexity", "minimax", "nvidia"],
  // Open-weights hosts: same OpenAI-compatible wire, HF-style model ids.
  ...["sambanova", "hyperbolic", "novita", "deepinfra", "siliconflow"],
  ...["nebius", "chutes", "venice", "cohere", "github-models"],
  ...["ollama-cloud"],
  // Flat-rate plans with a key of their own.
  ...["opencode-go", "alibaba-plan", "mimo-plan", "stepfun-plan"],
  // Servers you run yourself — keyless by default, like the local daemon.
  ...["lmstudio", "llamacpp", "vllm", "litellm", "ollama"],
];

const FLAGS: Record<string, FlagSpec> = {
  provider: { type: "string" },
  model: { type: "string" },
  "base-url": { type: "string" },
  key: { type: "string" },
  "key-stdin": { type: "boolean" },
};

const str = (v: string | boolean | undefined): string => (typeof v === "string" ? v : "");

export async function setupCommand(profile: string, args: string[]): Promise<number> {
  const { values } = parseFlags(args, FLAGS);
  if (values.key !== undefined) {
    printError("do not put secrets in command history; pipe the key to `regent setup --key-stdin`");
    return 2;
  }
  // Ignored, a mistyped --provider set up the default one and said it was done.
  const bad = unknownFlags(args, FLAGS);
  if (bad.length > 0) {
    printError(`unknown option: ${bad.join(" ")}   (regent setup --help)`);
    return 2;
  }
  let pipedKey = "";
  if (values["key-stdin"] === true) {
    try {
      const streamed = readFileSync(0, "utf8");
      pipedKey = streamed.replace(/\r?\n$/, "");
    } catch (error) {
      printError(`could not read the setup key from stdin: ${String(error)}`);
      return 1;
    }
    if (!pipedKey || /[\r\n\0]/.test(pipedKey)) {
      printError("the setup key from stdin must be one non-empty line without NUL bytes");
      return 1;
    }
  }
  const anyFlag =
    values.provider !== undefined ||
    values.model !== undefined ||
    values["base-url"] !== undefined ||
    values["key-stdin"] === true;

  const why = whyNot(regentHome(profile));
  if (why) {
    printError(`${why}. Regent keeps his things there; REGENT_HOME names another folder`);
    return 1;
  }

  // Interactive default: the Ink wizard. Lazy import keeps the scripted path
  // free of Ink; if the deacon is unreachable the wizard defers back here.
  if (!anyFlag && process.stdin.isTTY) {
    const { runSetupWizard } = await import("./runSetupWizard.tsx");
    const code = await runSetupWizard(profile);
    if (code !== 2) return code; // 2 = wizard unavailable → linear fallback
    out(style.grey("falling back to prompt-based setup"));
  }

  // With nobody to ask, the usual provider replaced one that worked.
  if (!values.provider && !process.stdin.isTTY) {
    printError("setup needs a terminal to ask you in, or at least --provider and --model");
    return 2;
  }
  return linearSetup(profile, {
    provider: str(values.provider),
    model: str(values.model),
    baseUrl: str(values["base-url"]),
    key: pipedKey,
  });
}

interface Prefills {
  provider: string;
  model: string;
  baseUrl: string;
  key: string;
}

// The scriptable line-prompt flow (also the non-TTY and no-deacon fallback).
async function linearSetup(profile: string, pre: Prefills): Promise<number> {
  const home = regentHome(profile);

  banner("Regent Setup");
  if (!process.stdin.isTTY) {
    out(`  ${style.grey("non-interactive input: defaults apply where no flag is given")}`);
  }
  section("Model & Provider", "Choose your AI provider, default model, and credentials.");

  let provider = pre.provider;
  if (!provider) {
    out(`  ${style.grey(`providers: ${PROVIDERS.join(", ")}`)}`);
    provider = ask("Provider", "anthropic");
  }
  if (!PROVIDERS.includes(provider)) {
    printError(`unknown provider "${provider}" (choose: ${PROVIDERS.join(", ")})`);
    return 1;
  }

  // Every self-hosted backend is key-optional. Only Ollama exposes a stable
  // discovery endpoint worth probing during setup; the others still accept
  // --base-url and an optional --key for protected local servers.
  const isLocal = LOCAL_PROVIDERS.has(provider);
  let baseUrl = pre.baseUrl;
  if (isLocal && !baseUrl) {
    const usual = serverAddress(provider, "") ?? "";
    const typed = serverAddress(provider, ask(`Where ${provider} runs`, usual));
    if (typed && typed !== usual) baseUrl = typed;
  }
  const address = isLocal ? serverAddress(provider, baseUrl) : undefined;
  if (isLocal && !address) {
    printError(`"${baseUrl}" is no address. One looks like http://localhost:8080`);
    return 1;
  }
  const installed = address ? await localModels(provider, address) : undefined;
  if (address) showServer(provider, address, installed);

  // A suggestion only where it's that provider's own id (the engine's
  // catalog, checked live 2026-12-16); any other provider is asked, since a
  // Claude id offered to OpenAI or Groq failed at the first call.
  const defaultModel = RECOMMENDED[provider] ?? "";
  let model = pre.model;
  if (!model) model = ask("Default model", defaultModel);
  if (!model) {
    printError(`a model id is required for ${provider} (use --model <id>)`);
    return 1;
  }

  // In the wizard only a server you run is asked for its address; here any is,
  // for scripts and air-gapped OpenAI-compatible hosts.
  if (!baseUrl && !isLocal) {
    out(`  ${style.grey("an address of your own, or blank for the usual one")}`);
    baseUrl = ask("Base URL", "");
  }

  // A key found or typed lands in `keyed`; with none, the provider stays bound
  // to `bare`, so that is the var every message below names.
  const bare = keyVarFor(home, provider, baseUrl, false);
  const keyed = keyVarFor(home, provider, baseUrl, true);
  let key = selectSetupKey(pre.key, isLocal, keyed);
  if (!isLocal && keyed === GENERIC_KEY_VAR) {
    const verdict = shellKeyVerdict(pre.key, baseUrl, process.stdin.isTTY === true, (q) =>
      /^y/i.test(ask(q, "n")),
    );
    if (!verdict.ok) {
      printError(shellKeyRefusal(baseUrl));
      return 1;
    }
    key = verdict.key;
  }
  if (!key && !isLocal) {
    out(
      `  ${style.grey(`API key (it shows while you type). Blank: add it later as ${bare} with \`regent keys set\``)}`,
    );
    key = ask("API key", "");
  }

  mkdirSync(home, { recursive: true });
  writeEnv(home, keyed, key);
  const saved = writeConfig(home, provider, model, baseUrl, key !== "");
  if (saved.status !== "ok") {
    printError(explainConfigFailure(saved));
    return 1;
  }
  markSetupDone(home);

  const silent = installed ? undefined : address;
  summary({ home, provider, model, baseUrl, key, isLocal, keyVar: bare, silent });
  return 0;
}

// Synchronous line prompt via Bun's built-in `prompt`. Reliable for sequential
// questions, where node:readline's async `question` proved flaky under Bun.
function ask(label: string, def: string): string {
  const answer = prompt(`  ${def ? `${label} [${def}]:` : `${label}:`}`);
  const value = (answer ?? "").trim();
  return value || def;
}
