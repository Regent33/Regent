// `regent mcp serve` — exec the MCP server over inherited stdio so an MCP
// client that spawns this command talks straight to it.
//
// The server is `regent-deacon mcp`, not a separate `regent-mcp` binary: that
// binary was never packaged by CI or either installer, so this command failed
// with "regent-mcp not found" on every machine that installed rather than built
// from source. It lives in the deacon crate already, so the subcommand costs
// nothing to ship.

import { spawn } from "node:child_process";
import { EXIT } from "@app/cli/exit.ts";
import { engineError, type OwnerIo, ownerIo, terminalText } from "@app/cli/ownerIo.ts";
import { printError } from "@app/cli/runtime.ts";
import { locateBinary, regentHome } from "@shared/infrastructure/deacon/locate.ts";
import { parseMcp, unsafeValue } from "./mcpArgs.ts";
import { type McpIo, manage, preview } from "./mcpManagement.ts";

function serve(profile: string): Promise<number> {
  const located = locateBinary("regent-deacon", "REGENT_DEACON_PATH");
  if (!located.ok) {
    printError(located.error.message);
    return Promise.resolve(1);
  }
  const home = regentHome(profile);
  return new Promise<number>((resolve) => {
    const child = spawn(located.value, ["mcp"], {
      stdio: "inherit",
      env: { ...process.env, REGENT_HOME: home },
    });
    child.on("error", (e) => {
      printError(e.message);
      resolve(1);
    });
    child.on("exit", (code) => resolve(code ?? 0));
  });
}

export interface Server {
  url?: string;
  authorized?: boolean;
  name: string;
  revision: string;
  enabled: boolean;
  transport: "stdio" | "http";
  command?: string;
  args?: string[];
  status: string;
  tools: string[];
  /** The same with what each one does. Missing from an older engine. */
  tool_list?: { name: string; about: string; paid?: boolean }[];
  allow_chat: boolean;
  allow_tools: string[];
  without_asking?: boolean;
}

export interface Catalog {
  editable?: boolean;
  servers: Server[];
  presets: {
    id?: string;
    category?: string;
    hint?: string;
    spends?: boolean;
    url?: string;
    command?: string;
    args?: string[];
    label: string;
    status: string;
    docs: string;
  }[];
}

const SPENDS = "Uses your credits there. Regent asks first.";

function showCatalog(catalog: Catalog, io: OwnerIo): void {
  if (catalog.servers.length === 0) {
    io.line("No MCP servers configured. Run regent mcp --help to add one.");
  }
  for (const s of catalog.servers) {
    const state = s.enabled ? "enabled" : "disabled";
    const count = `${s.tools.length} tool${s.tools.length === 1 ? "" : "s"}`;
    const status = s.status === state ? state : `${state} · ${s.status}`;
    io.line(
      terminalText(
        `${s.name} (${s.transport}) · ${status} · ${count} · chat ${s.allow_chat ? "on" : "off"}`,
      ),
    );
    if (s.allow_tools.length) {
      const names = (list: string[]) => list.map(terminalText).join(", ");
      const off = s.tools.filter((tool) => !s.allow_tools.includes(tool));
      io.line(`  Allowed tools: ${names(s.allow_tools)}`);
      if (off.length > 0) {
        io.line(`  Switched off: ${names(off)}`);
        io.line(`  Allow all of them with: regent mcp set ${terminalText(s.name)} --allow-all`);
      }
    }
    if (s.without_asking) io.line("  Used without asking");
  }
  if (catalog.presets.length > 0) io.line("Presets");
  for (const p of catalog.presets) {
    io.line(terminalText(`  ${p.label} · ${p.status} · ${p.docs}`));
  }
}

async function confirmConnection(catalog: Catalog, name: string, io: OwnerIo): Promise<boolean> {
  const server = catalog.servers.find((s) => s.name === name);
  if (!server) {
    io.error(`No configured server called ${name}. Run regent mcp list or add it first.`);
    return false;
  }
  if (server.transport === "http") return true;
  const { command, args = [] } = server;
  if (server.transport !== "stdio" || !command || [command, ...args].some(unsafeValue)) {
    io.error(
      "Cannot safely preview this local command. Check its path and remove any credentials.",
    );
    return false;
  }
  const argv = JSON.stringify([command, ...args]);
  if (
    await io.ask(
      `Connecting ${name} runs a local program with your permissions. Run ${argv} and enable this server?`,
    )
  ) {
    return true;
  }
  io.error("Server not connected. Run this in a terminal and confirm with y.");
  return false;
}

interface Change {
  ok: boolean;
  name: string;
  tools?: string[];
  /** What the owner should know about it: tools that had to be left out. */
  notes?: string[];
}

export async function mcpCommand(
  profile: string,
  args: readonly string[],
  io: McpIo = ownerIo,
): Promise<number> {
  if (args[0] === "serve" && args.length === 1) return serve(profile);
  const parsed = parseMcp(args);
  if (!parsed.ok) {
    io.error(parsed.error);
    return EXIT.usage;
  }
  const request = parsed.value;
  return io.withClient(profile, async (client) => {
    let revision: string | undefined;
    if (request.verb !== "add") {
      const catalog = await client.call<Catalog>("mcp.list", {});
      if (!catalog.ok) {
        io.error(engineError(catalog.error));
        return EXIT.failure;
      }
      if (request.verb === "list") {
        showCatalog(catalog.value, io);
        return EXIT.ok;
      }
      if (request.verb === "catalog") {
        const q = request.params.name.toLowerCase();
        const items = catalog.value.presets.filter((p) =>
          [p.id, p.label, p.category].join(" ").toLowerCase().includes(q),
        );
        for (const p of items)
          io.line(
            terminalText(
              [p.id, p.label, p.category, p.status, p.hint, p.spends && SPENDS, p.docs]
                .filter(Boolean)
                .join(" · "),
            ),
          );
        if (!items.length) io.line("No matching connectors.");
        return EXIT.ok;
      }
      if (request.verb === "remove" || request.verb === "disconnect") {
        const { name } = request.params;
        const server = catalog.value.servers.find((s) => s.name === name);
        if (!server?.revision) {
          io.error("Unknown MCP server.");
          return EXIT.failure;
        }
        const remove = request.verb === "remove";
        if (remove || server.authorized) {
          const verb = remove ? "Remove the saved MCP server" : "Disconnect";
          const target = preview(server) ?? "(target unavailable)";
          const warning = server.authorized ? " This also clears the saved credential." : "";
          if (!(await io.ask(terminalText(`${verb} ${name} ${target}?${warning}`)))) {
            io.error("No change made. Confirm with y to proceed.");
            return EXIT.failure;
          }
        }
        if (catalog.value.editable) revision = server.revision;
      } else if (request.verb !== "connect")
        return manage(client, io, catalog.value, request.verb, request.params);
      else {
        const { name } = request.params;
        if (!(await confirmConnection(catalog.value, name, io))) return EXIT.failure;
        revision = catalog.value.servers.find((s) => s.name === name)?.revision;
        if (!revision) {
          io.error("The engine did not identify the reviewed server. Update Regent and retry.");
          return EXIT.failure;
        }
      }
    }
    const { name } = request.params;
    const params = revision ? { name, revision } : request.params;
    const result = await client.call<Change>(`mcp.${request.verb}`, params, 65_000);
    if (!result.ok) {
      io.error(engineError(result.error));
      return EXIT.failure;
    }
    if (result.value?.ok !== true || result.value.name !== name) {
      io.error("The engine did not confirm the requested change. Check regent mcp list.");
      return EXIT.failure;
    }
    switch (request.verb) {
      case "add":
        io.line(`Added ${name} (disabled). Run regent mcp connect ${name} to enable it.`);
        break;
      case "connect": {
        const count = result.value.tools?.length;
        io.line(
          `Connected ${name}${count === undefined ? "" : ` · ${count} tool${count === 1 ? "" : "s"}`}`,
        );
        for (const note of result.value.notes ?? []) io.line(terminalText(`  ${note}`));
        if (count) io.line(`  See them, or allow only some: regent mcp show ${name}`);
        break;
      }
      case "disconnect":
        io.line(`Disconnected ${name}. Its settings are saved.`);
        break;
      case "remove":
        io.line(`Removed ${name}.`);
        break;
    }
    return EXIT.ok;
  });
}
