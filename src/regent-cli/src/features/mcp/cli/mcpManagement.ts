import type { OwnerIo } from "@app/cli/ownerIo.ts";
import { engineError, terminalText } from "@app/cli/ownerIo.ts";
import { readStdin, secretFromStdin } from "@app/cli/secretStdin.ts";
import { openSignIn } from "@shared/infrastructure/signInPage.ts";
import type { IRpcClient } from "@shared/kernel/contracts.ts";
import { parseMcp, unsafeValue } from "./mcpArgs.ts";
import type { Catalog, Server } from "./mcpCommand.ts";

export interface McpIo extends OwnerIo {
  secret?: (label: string) => Promise<string>;
  open?: (url: string) => Promise<void>;
  signal?: AbortSignal;
}

export function preview(s: Server) {
  const values = s.transport === "http" ? [s.url] : [s.command, ...(s.args ?? [])];
  if (values.some((v) => !v || unsafeValue(v))) return;
  return s.transport === "http" ? s.url : JSON.stringify(values);
}

type Params = Record<string, unknown> & { name: string };
async function change(client: IRpcClient, io: McpIo, verb: string, params: Params) {
  const r = await client.call<{ ok: boolean; name: string }>(`mcp.${verb}`, params, 65000);
  if (!r.ok) {
    io.error(engineError(r.error));
    return 1;
  }
  if (!r.value?.ok || r.value.name !== params.name) {
    io.error("Unconfirmed MCP edit. Refresh the server list.");
    return 1;
  }
  return 0;
}
async function login(client: IRpcClient, io: McpIo, server: Server, clientId?: unknown) {
  const { name, revision } = server;
  if (
    !server.url?.startsWith("https://") ||
    !(await io.ask(`Sign in at ${server.url} and store the grant for ${name}?`))
  ) {
    io.error("Not signed in. It needs an https server and your y in a terminal.");
    return 1;
  }
  const r = await client.call<{ url: string; ticket: string; name: string }>(
    "mcp.authorize",
    { name, revision, ...(clientId ? { client_id: clientId } : {}) },
    25000,
  );
  if (!r.ok) {
    io.error(engineError(r.error));
    return 1;
  }
  const { ticket, url } = r.value;
  if (!ticket || r.value.name !== name || io.signal?.aborted) return 1;
  try {
    await (io.open ?? openSignIn)(url);
  } catch {
    io.error("Could not open the browser.");
    return 1;
  }
  io.line("Complete sign-in in your browser.");
  for (let n = 0; n < 160; n++) {
    await new Promise((resolve) => setTimeout(resolve, 1000));
    if (io.signal?.aborted) return 1;
    const result = await client.call<{ name: string; ok?: boolean; pending?: boolean }>(
      "mcp.finish",
      { name, revision, ticket },
    );
    if (!result.ok) {
      io.error(engineError(result.error));
      return 1;
    }
    if (result.value.name !== name) return 1;
    if (result.value.pending === true) continue;
    if (result.value.ok !== true) return 1;
    io.line(`Signed in. Connect ${name} to discover tools.`);
    return 0;
  }
  io.error("Sign-in expired.");
  return 1;
}

async function credential(client: IRpcClient, io: McpIo, server: Server) {
  const { name, revision } = server;
  const trello = server.transport === "stdio" && name === "trello";
  if (server.transport !== "http" && !trello) {
    io.error("This local adapter manages its own credentials.");
    return 1;
  }
  const target = preview(server);
  if (!target || (!io.secret && process.stdin.isTTY)) {
    io.error("Pipe the credential over stdin, or use /mcp credential in chat for masked input.");
    return 1;
  }
  if (io.secret && !(await io.ask(`Store credentials for ${target} in the system vault?`)))
    return 1;
  let token: string, api_key: string | undefined;
  try {
    if (io.secret) {
      if (trello) api_key = await io.secret("Trello API key");
      token = await io.secret(trello ? "Trello access token" : "Bearer token");
    } else {
      const value = secretFromStdin(readStdin);
      if (trello) {
        ({ token, api_key } = JSON.parse(value));
      } else token = value;
    }
    if (
      typeof token !== "string" ||
      !token ||
      (trello && (typeof api_key !== "string" || !api_key))
    )
      throw Error();
  } catch {
    io.error("Credential entry cancelled or invalid.");
    return 1;
  }
  const result = await change(client, io, "credential", {
    name,
    revision,
    credential: { token, ...(trello ? { api_key } : {}) },
  });
  if (!result) io.line(`Saved in the system vault. Connect ${name} to discover tools.`);
  return result;
}

export async function manage(
  client: IRpcClient,
  io: McpIo,
  catalog: Catalog,
  verb: string,
  params: Params,
) {
  const { name } = params;
  if (verb === "preset") {
    const p = catalog.presets.find((x) => x.id === params.preset);
    if (!p || (!p.url && !p.command)) {
      io.error(
        terminalText(
          [p?.hint, "Adapter or URL required. Use add with --command or --url.", p?.docs]
            .filter(Boolean)
            .join(" "),
        ),
      );
      return 1;
    }
    const args = p.url
      ? ["--url", p.url]
      : ["--command", p.command ?? "", ...(p.args ?? []).map((a) => `--arg=${a}`)];
    const parsed = parseMcp(["add", name, ...args]);
    if (!parsed.ok || parsed.value.verb !== "add") {
      io.error("Unsafe or unsupported preset.");
      return 1;
    }
    const result = await change(client, io, "add", parsed.value.params);
    if (!result) io.line(`Added ${name} (disabled). Review with mcp show before connecting.`);
    return result;
  }
  const s = catalog.servers.find((x) => x.name === name);
  if (!s?.revision) {
    io.error("Unknown server. Run regent mcp list.");
    return 1;
  }
  const target = preview(s);
  if (verb === "show") {
    io.line(
      terminalText(
        [name, s.status, s.authorized ? "signed in" : "", target ?? "unavailable"]
          .filter(Boolean)
          .join(" · "),
      ),
    );
    io.line(
      terminalText(
        "Chat " +
          (s.allow_chat ? "on" : "off") +
          " · allowed " +
          (s.allow_tools.join(", ") || "all"),
      ),
    );
    const tools: NonNullable<Server["tool_list"]> =
      s.tool_list ?? s.tools.map((tool) => ({ name: tool, about: "" }));
    for (const tool of tools) {
      const on = s.allow_tools.length === 0 || s.allow_tools.includes(tool.name);
      const about = `${tool.paid ? " · costs money or credits, always asks" : ""}${tool.about && ` · ${tool.about}`}`;
      io.line(terminalText(`  ${on ? "on " : "off"}  ${tool.name}${about}`));
    }
    if (tools.length > 0) {
      io.line(`Allow only some: regent mcp set ${name} --allow-tool <tool>, once for each.`);
      io.line(`Allow all of them: regent mcp set ${name} --allow-all`);
    } else io.line("Connect it to see its tools.");
    return 0;
  }
  if (verb === "credential") return credential(client, io, s);
  if (verb === "login" && target) return login(client, io, s, params.client_id);
  if (verb !== "edit" && verb !== "set") return 1;
  const consequence =
    verb === "edit"
      ? "This disconnects the server, clears its credentials and turns off chat access."
      : "This changes which tools and chat sessions can use this server.";
  if (!(await io.ask(terminalText(`Update ${name} ${JSON.stringify(params)}? ${consequence}`)))) {
    io.error("No change made. Run this in a terminal and confirm with y.");
    return 1;
  }
  const result = await change(client, io, verb, { ...params, revision: s.revision });
  if (!result)
    io.line(`Updated ${params.new_name ?? name}${verb === "edit" ? " (disconnected)." : "."}`);
  return result;
}
