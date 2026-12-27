import { isAbsolute } from "node:path";
import { parseArgs } from "node:util";
import { err, ok, type Result } from "@shared/kernel/result.ts";

import { parseAccess } from "./mcpAccess.ts";

type Request =
  | { verb: "list" }
  | {
      verb:
        | "edit"
        | "set"
        | "credential"
        | "login"
        | "preset"
        | "show"
        | "catalog"
        | "add"
        | "connect"
        | "disconnect"
        | "remove";
      params: { name: string } & Record<string, unknown>;
    };

const usage = "Run regent mcp --help for usage.";
const addUsage =
  "Use regent mcp add <name> with either --url <url> or --command <absolute-path> [--arg <value>]…";
const value = { type: "string", multiple: true } as const;

// A rejected argument must never appear in an error, even for unknown flags.
function addOptions(args: string[]) {
  try {
    return parseArgs({
      args,
      strict: true,
      allowPositionals: false,
      options: { url: value, command: value, arg: value, "allow-tool": value },
    }).values;
  } catch {
    return null;
  }
}

function validEndpoint(raw: string): boolean {
  if (/[?#\s\\]/.test(raw) || !/^https?:\/\//i.test(raw)) return false;
  const url = URL.parse(raw);
  if (!url || url.username || url.password) return false;
  return (
    url.protocol === "https:" || /^(?:localhost|127\.\d+\.\d+\.\d+|\[::1\])$/.test(url.hostname)
  );
}

export function unsafeValue(s: string): boolean {
  return (
    /[\p{Cc}\p{Cf}\p{Zl}\p{Zp}]/u.test(s) ||
    /(?:^|[^a-z0-9])(?:api[-_]?key|token|secret|password|passwd|auth(?:orization)?|bearer)(?:$|[^a-z0-9])/i.test(
      s,
    ) ||
    /(?:sk-|gh[pousr]_|github_pat_|xox[baprs]-)[\w-]{8,}/i.test(s) ||
    /:\/\/[^/\s]*@/.test(s)
  );
}

export function parseMcp(args: readonly string[]): Result<Request, string> {
  const [input = "list", name, ...rest] = args;
  const verb = input === "delete" ? "remove" : input;
  if (verb === "catalog") return ok({ verb, params: { name: args.slice(1).join(" ") } });

  if (verb === "list" && args.length <= 1) return ok({ verb });
  if (!name || !/^[a-z0-9][a-z0-9_-]{0,31}$/.test(name) || name.includes("__")) {
    return err(
      `Give a server name of 1 to 32 lowercase letters, digits, hyphens or single underscores. ${usage}`,
    );
  }
  if (
    verb === "rename" &&
    rest.length === 1 &&
    /^[a-z0-9][a-z0-9_-]{0,31}$/.test(rest[0] ?? "") &&
    !rest[0]?.includes("__")
  )
    return ok({ verb: "edit", params: { name, new_name: rest[0] } });
  if (verb === "set") return parseAccess(name, rest);
  if (
    verb === "add" &&
    rest.length === 2 &&
    rest[0] === "--preset" &&
    /^[a-z0-9_-]+$/.test(rest[1] ?? "")
  )
    return ok({ verb: "preset", params: { name, preset: rest[1] } });
  if (
    verb === "login" &&
    rest.length === 2 &&
    rest[0] === "--client-id" &&
    rest[1] &&
    !unsafeValue(rest[1])
  )
    return ok({ verb, params: { name, client_id: rest[1] } });
  if (
    verb === "credential" ||
    verb === "login" ||
    verb === "show" ||
    verb === "connect" ||
    verb === "disconnect" ||
    verb === "remove"
  ) {
    return rest.length === 0 ? ok({ verb, params: { name } }) : err(usage);
  }
  if (verb !== "add" && verb !== "edit") return err(usage);
  const flags = addOptions(rest);
  if (!flags || (flags.url?.length ?? 0) + (flags.command?.length ?? 0) !== 1) {
    return err(addUsage);
  }
  const tools = flags["allow-tool"];
  if (tools?.some((tool) => !tool.trim()) || Object.values(flags).flat().some(unsafeValue)) {
    return err("Give plain, non-secret values only. Never put credentials in CLI arguments.");
  }
  const common = tools ? { name, allow_tools: tools } : { name };
  const url = flags.url?.[0];
  if (url !== undefined) {
    if (flags.arg) return err("--arg applies only to a local --command.");
    if (!validEndpoint(url)) {
      return err("Use HTTPS or loopback HTTP without credentials, query strings or fragments.");
    }
    return ok({ verb, params: { ...common, url } });
  }
  const command = flags.command?.[0];
  if (!command || !isAbsolute(command)) return err(addUsage);
  return ok({ verb, params: { ...common, command, args: flags.arg ?? [] } });
}
