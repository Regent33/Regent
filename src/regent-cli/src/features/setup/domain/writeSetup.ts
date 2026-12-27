// Setup's persistence: .env (secrets, owner-only atomic write) + config.yaml
// (behavior, through the deacon's validated write). Shared by the linear flag
// path and the Ink wizard so there is exactly one way setup writes to disk.
import { mkdirSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { type DeaconConfigResult, setConfigKeys } from "@features/inspect/cli/deaconConfig.ts";
import { updateDotenv } from "@shared/infrastructure/storage/dotenvFile.ts";
import { lockDownFile } from "@shared/infrastructure/storage/lockdown.ts";
import YAML from "yaml";
import { GENERIC_KEY_VAR, isOwnKeyVar, providerKeyVar } from "./providerKeys.ts";

/**
 * The key to save: the one given, else (for a cloud provider) the key already
 * in the environment under `keyVar`, the var setup will bind the provider to.
 * That is the provider's own var for its own host, so a key is never borrowed
 * for a host it was not issued for. The generic slot is never borrowed here:
 * it can hold any provider's key (see `borrowGenericKey`).
 */
export function selectSetupKey(
  explicitKey: string,
  isLocal: boolean,
  keyVar: string,
  environment: Readonly<Record<string, string | undefined>> = process.env,
): string {
  if (explicitKey) return explicitKey;
  return isLocal || keyVar === "" || keyVar === GENERIC_KEY_VAR ? "" : environment[keyVar] || "";
}

export type ShellKeyVerdict = { readonly ok: true; readonly key: string } | { readonly ok: false };

/**
 * A custom host binds `REGENT_API_KEY`, and a value exported in the shell beats
 * the saved one at runtime, so whatever the owner saves would be shadowed. With
 * such a value present, setup goes on only if the owner accepts it for this host:
 * they answered yes (interactive, `confirm`, default No), or the explicit key
 * equals it. Anything else is refused, so setup stops before writing a thing.
 * Nothing exported: `explicitKey` passes through untouched.
 */
export function shellKeyVerdict(
  explicitKey: string,
  baseUrl: string,
  interactive: boolean,
  confirm: (question: string) => boolean,
  environment: Readonly<Record<string, string | undefined>> = process.env,
): ShellKeyVerdict {
  const shell = environment[GENERIC_KEY_VAR] || "";
  if (!shell) return { ok: true, key: explicitKey };
  if (explicitKey) return explicitKey === shell ? { ok: true, key: shell } : { ok: false };
  const yes =
    interactive && confirm(`Use the ${GENERIC_KEY_VAR} from your shell for ${baseUrl} (y/N)?`);
  return yes ? { ok: true, key: shell } : { ok: false };
}

/**
 * The var `provider`'s key lives in. A key goes only to the host it was issued
 * for, so a binding the owner already has is kept unless it points at the wrong
 * host:
 * - bound to the generic slot (`REGENT_API_KEY`, a gateway's key) while the base
 *   URL resolves to the provider's own default host: moves to the provider's own
 *   var. Typing a new key does the same. (A keyless local server has no own var
 *   to move to, so it keeps the binding.)
 * - bound to the provider's own var or one of its `_2`..`_8` slots while the base
 *   URL points at another host (`baseUrl`): moves to the generic slot.
 * A var the owner picked by hand is always kept.
 */
export function setupKeyVar(
  provider: string,
  existingKeyEnv: string | undefined,
  hasKey: boolean,
  baseUrl = "",
) {
  const own = providerKeyVar(provider, hasKey, baseUrl);
  const kept = existingKeyEnv?.trim() ?? "";
  const gatewayKeyOnOwnHost = kept === GENERIC_KEY_VAR && own !== GENERIC_KEY_VAR && own !== "";
  const ownKeyOnForeignHost = own === GENERIC_KEY_VAR && isOwnKeyVar(provider, kept);
  return kept !== "" && !gatewayKeyOnOwnHost && !ownKeyOnForeignHost ? kept : own;
}

interface ExistingProvider {
  readonly api_key_env?: string;
  readonly models?: readonly string[];
}

interface SetupConfigInput {
  readonly provider: string;
  readonly model: string;
  readonly baseUrl: string;
  readonly constitution: boolean;
  readonly keyConfigured: boolean;
  readonly existing?: ExistingProvider;
}

/** Pure setup-to-config contract, exported so onboarding can lock it under TDD. */
export function setupConfigEntries({
  provider,
  model,
  baseUrl,
  constitution,
  keyConfigured,
  existing,
}: SetupConfigInput): readonly (readonly [string, unknown])[] {
  const models = [...(existing?.models ?? [])].filter((item) => item.trim() !== "");
  if (!models.includes(model)) models.push(model);
  const apiKeyEnv = setupKeyVar(provider, existing?.api_key_env, keyConfigured, baseUrl);

  return [
    ["model.provider", provider],
    ["model.default", model],
    ["model.base_url", baseUrl || null],
    [`providers.${provider}.kind`, provider],
    [`providers.${provider}.base_url`, baseUrl || null],
    [`providers.${provider}.api_key_env`, apiKeyEnv],
    [`providers.${provider}.models`, models],
    ["agents_defaults.primary", { provider, model }],
    ["constitution.enabled", constitution],
  ];
}

function readExistingProvider(home: string, provider: string): ExistingProvider | undefined {
  try {
    const doc = YAML.parse(readFileSync(join(home, "config.yaml"), "utf8")) as {
      providers?: Record<string, ExistingProvider>;
    } | null;
    return doc?.providers?.[provider];
  } catch {
    // The validated writer below reports malformed YAML without changing it.
    return undefined;
  }
}

/** The var setup writes this run's key to (what config.yaml binds the provider
 * to), given whatever binding config.yaml already has for it. */
export function keyVarFor(
  home: string,
  provider: string,
  baseUrl: string,
  hasKey: boolean,
): string {
  return setupKeyVar(provider, readExistingProvider(home, provider)?.api_key_env, hasKey, baseUrl);
}

/** Upsert `varName` in .env, preserving other lines. The temporary file
 * is owner-only before it becomes the live file, so an ACL failure leaves the
 * previous configuration untouched. No key → no write (the caller warns). */
export function writeEnv(
  home: string,
  varName: string,
  key: string,
  protect: (path: string) => void = lockDownFile,
): void {
  if (!key || !varName) return;
  if (/[\r\n\0]/.test(key)) {
    throw new Error(`${varName} must be a single line and cannot contain NUL bytes`);
  }
  updateDotenv(join(home, ".env"), { [varName]: key }, protect);
}

/**
 * Merge provider/model/base_url into config.yaml, preserving every other key
 * (re-running setup to switch provider must take effect). An empty base_url
 * removes the key so the deacon uses the provider's own default endpoint.
 *
 * This used to parse the file itself and, on a parse error, "start fresh" — i.e.
 * re-running setup on a machine with one bad line in config.yaml silently
 * replaced the whole file. The write now goes through the deacon's validated,
 * locked, atomic path like every other config change, so a malformed file is
 * REPORTED and left alone, and a provider the deacon does not know is refused
 * here instead of bricking the next launch.
 */
export function writeConfig(
  home: string,
  provider: string,
  model: string,
  baseUrl: string,
  constitution: boolean,
  keyConfigured: boolean,
): DeaconConfigResult {
  mkdirSync(home, { recursive: true });
  const existing = readExistingProvider(home, provider);
  return setConfigKeys(
    home,
    setupConfigEntries({
      provider,
      model,
      baseUrl,
      constitution,
      keyConfigured,
      ...(existing ? { existing } : {}),
    }),
  );
}
