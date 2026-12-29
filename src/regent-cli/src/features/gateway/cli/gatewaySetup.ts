// A platform accepts only its own named fields. Values always come from a
// single-line pipe. Errors must never repeat rejected arguments or stdin.
import { join } from "node:path";
import { parseArgs } from "node:util";
import { hiddenLine } from "@app/cli/hiddenLine.ts";
import { out, printError } from "@app/cli/runtime.ts";
import { type ReadSecret, secretFromStdin } from "@app/cli/secretStdin.ts";
import { readDotenvLines, updateDotenv } from "@shared/infrastructure/storage/dotenvFile.ts";
import { isLocked } from "@shared/infrastructure/storage/keyLock.ts";
import {
  GATEWAY_PLATFORMS,
  type GatewayPlatform,
  gatewayPlatform,
  validGatewayField,
} from "../domain/platforms.ts";

const platforms = GATEWAY_PLATFORMS.map((p) => p.id).join(", ");
const usage = "regent gateway setup <platform> [--key NAME] --token-stdin";

function options(args: string[]) {
  try {
    const result = parseArgs({
      args,
      strict: true,
      allowPositionals: true,
      options: {
        key: { type: "string", multiple: true },
        "allowed-users": { type: "string", multiple: true },
        "token-stdin": { type: "boolean" },
        "no-start": { type: "boolean" },
      },
    });
    if (result.positionals.length > 1) return;
    const platform = gatewayPlatform(result.positionals[0] ?? "telegram");
    const flags = result.values;
    if (!platform || (flags.key?.length ?? 0) > 1 || (flags["allowed-users"]?.length ?? 0) > 1)
      return;
    const users = flags["allowed-users"]?.[0]?.split(",").map((id) => id.trim());
    if (users && (platform.id !== "telegram" || users.some((id) => !/^[1-9]\d*$/.test(id)))) return;
    const key = flags.key?.[0] ?? platform.required[0];
    if (!platform.required.includes(key) && !platform.optional?.includes(key)) return;
    return { platform, flags, key, users };
  } catch {
    return;
  }
}

function savedFields(home: string): Map<string, string> {
  const values = new Map<string, string>();
  for (const line of readDotenvLines(join(home, ".env"))) {
    const eq = line.indexOf("=");
    if (eq < 1 || line.trimStart().startsWith("#")) continue;
    const key = line.slice(0, eq).trim();
    if (!values.has(key))
      values.set(
        key,
        line
          .slice(eq + 1)
          .trim()
          .replace(/^"|"$/g, ""),
      );
  }
  return values;
}

// Both switches bypass auth for all platforms. An explicit restriction can
// retire the old auto-generated Telegram flag, never a global or shell override.
function openAccess(values: Map<string, string>, restrict = false): boolean {
  const enabled = (value: string | undefined) => /^(1|true)$/i.test(value ?? "");
  return (
    enabled(process.env.REGENT_ALLOW_ALL) ||
    enabled(process.env.REGENT_TELEGRAM_ALLOW_ALL) ||
    enabled(values.get("REGENT_ALLOW_ALL")) ||
    (!restrict && enabled(values.get("REGENT_TELEGRAM_ALLOW_ALL")))
  );
}

function requiredFields(platform: GatewayPlatform): string {
  const extra = platform.optional
    ? `. Optional fields include ${platform.optional.join(", ")}`
    : "";
  return `Required fields for ${platform.id} are ${platform.required.join(", ")}${extra}.`;
}

export function gatewayCheck(home: string, args: string[]): number {
  const platform = gatewayPlatform(args[0] ?? "");
  if (!platform || args.length !== 1) {
    printError(`Use regent gateway check <platform>. Choose from ${platforms}.`);
    return 2;
  }
  try {
    const saved = savedFields(home);
    // A locked field was checked when it was saved; it can't be read here.
    const missing = platform.required.filter((key) => {
      const value = saved.get(key) ?? "";
      return !isLocked(value) && !validGatewayField(key, value);
    });
    out("Checking saved fields only. No connection or account test was made.");
    out(requiredFields(platform));
    if (missing.length) printError(`Missing or invalid fields include ${missing.join(", ")}.`);
    if (openAccess(saved)) {
      printError(
        "An allow-all switch bypasses sender restrictions. Review both allow-all settings.",
      );
      return 1;
    }
    if (missing.length) return 1;
    out("Required fields are saved. Verify sender permissions before use.");
    return 0;
  } catch {
    printError("Could not read the gateway settings.");
    return 1;
  }
}

export function gatewaySetup(
  home: string,
  args: string[],
  readSecret: ReadSecret,
  start: () => Promise<number>,
  ask: ((question: string) => Promise<string | undefined>) | undefined = process.stdin.isTTY
    ? hiddenLine
    : undefined,
): number | Promise<number> {
  const parsed = options(args);
  if (!parsed) {
    printError(`Invalid platform, key or options. Pipe one value to ${usage}.`);
    printError(
      `Choose from ${platforms}. Use --allowed-users only with comma-separated Telegram IDs.`,
    );
    return 2;
  }
  const { platform, key, flags, users } = parsed;
  const telegram = platform.id === "telegram";
  if (!flags["token-stdin"] && ask) {
    if (telegram)
      out(
        "In Telegram, write /newbot to @BotFather and answer its questions. It sends you a token.",
      );
    return ask(`Paste ${key}, then Enter (it stays hidden): `).then((typed) => {
      if (typed?.trim()) return gatewaySetup(home, [...args, "--token-stdin"], () => typed, start);
      printError("nothing was saved");
      return 1;
    });
  }
  if (!flags["token-stdin"]) {
    printError(`Pipe one value to ${usage}. ${requiredFields(platform)}`);
    return 1;
  }
  try {
    if (telegram && openAccess(savedFields(home), !!users)) {
      printError(
        "Review REGENT_ALLOW_ALL and REGENT_TELEGRAM_ALLOW_ALL before setup. Use --allowed-users to replace a saved Telegram allow-all flag.",
      );
      return 1;
    }
    const value = secretFromStdin(readSecret);
    if (!validGatewayField(key, value)) {
      printError(
        key === "DISCORD_PUBLIC_KEY"
          ? "Discord interactions require the 64-character hex public key."
          : "Provide an HTTPS endpoint without credentials, query parameters or fragments.",
      );
      return 1;
    }
    const updates: Record<string, string | null> = { [key]: value };
    if (telegram) updates.REGENT_GATEWAY_PLATFORM = "telegram";
    if (users) {
      updates.REGENT_TELEGRAM_ALLOWED_USERS = users.join(",");
      updates.REGENT_TELEGRAM_ALLOW_ALL = null;
    }
    updateDotenv(join(home, ".env"), updates);
  } catch {
    printError(
      `Could not save ${key}. Check that stdin contains one nonempty line and Regent's folder is writable.`,
    );
    return 1;
  }
  out(`Saved ${key}.`);
  if (!telegram) {
    out(requiredFields(platform));
    out(
      `Run regent gateway check ${platform.id}, then regent gateway stop and regent gateway start.`,
    );
    return 0;
  }
  out(
    "Review existing sender permissions and pairings. Use --allowed-users to set Telegram operators.",
  );
  if (flags["no-start"]) {
    out("Run regent gateway start when ready.");
    return 0;
  }
  return start();
}
