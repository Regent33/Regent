import { err, ok, type Result } from '@/shared/kernel/result';

/** One tool a connector offers, as the engine describes it. */
export interface McpTool {
  readonly name: string;
  readonly about: string;
  /** It says of itself that it changes nothing. */
  readonly reads: boolean;
  /** It costs the owner money or credits, so it always asks. Missing from an older engine. */
  readonly paid?: boolean;
}

export interface McpServer {
  readonly revision: string;
  readonly authorized?: boolean;
  readonly name: string;
  readonly enabled: boolean;
  readonly transport: 'http' | 'stdio';
  readonly url?: string | null;
  readonly command?: string;
  readonly args?: readonly string[];
  readonly status: string;
  readonly tools: readonly string[];
  /** The same with their descriptions. Missing from an older engine. */
  readonly tool_list?: readonly McpTool[];
  /** Acts without a question each time. Missing from an older engine. */
  readonly without_asking?: boolean;
  readonly allow_chat: boolean;
  readonly allow_tools: readonly string[];
}

export interface McpPreset {
  readonly id: string;
  readonly label: string;
  readonly status: string;
  readonly url?: string | null;
  readonly docs: string;
  readonly command?: string;
  readonly args?: readonly string[];
}

export interface McpCatalog {
  /** What the engine said about the last change: tools it had to leave out. */
  readonly notes?: readonly string[];
  readonly oauth?: boolean;
  readonly vault?: boolean;
  readonly editable?: boolean;
  readonly servers: readonly McpServer[];
  readonly presets: readonly McpPreset[];
}

export interface McpDraft {
  readonly original?: { name: string; revision: string };
  readonly name: string;
  readonly transport: McpServer['transport'];
  readonly target: string;
  readonly args: string;
  readonly tools: string;
}

type AddServer = { name: string; allow_tools: string[]; allow_chat: false }
  & ({ url: string } | { command: string; args: string[] });

export type McpChange =
  | { method: 'edit'; params: Omit<AddServer, 'allow_chat'> & { new_name: string; revision: string }
      & ({ url: string } | { command: string; args: string[] }) }
  | { method: 'add'; params: AddServer }
  | { method: 'credential'; params: { name: string; revision: string; credential: { token: string; api_key?: string } } }
  | { method: 'authorize'; params: { name: string; revision: string; client_id?: string } }
  | { method: 'connect'; params: { name: string; revision: string } }
  | { method: 'remove' | 'disconnect'; params: { name: string; revision?: string } }
  | { method: 'set'; params: { name: string; revision?: string } & ({ allow_chat: boolean } | { allow_tools: string[] } | { without_asking: boolean }) };

/** What to save when `on` are ticked of what it offers: all of them is an empty
 * list, and then its new tools are on too. Undefined: nothing is ticked, which
 * must never be saved as "all". */
export function toolChoice(offered: readonly string[], on: ReadonlySet<string>): string[] | undefined {
  const ticked = offered.filter((name) => on.has(name));
  if (ticked.length === 0) return undefined;
  return ticked.length === offered.length ? [] : ticked;
}

export function findMcpTools(tools: readonly McpTool[], typed: string): readonly McpTool[] {
  const plain = (text: string) => text.toLowerCase().replace(/[_-]+/g, ' ');
  const words = plain(typed).trim();
  return tools.filter((tool) => plain(`${tool.name} ${tool.about}`).includes(words));
}

export function validName(name: string): boolean {
  return /^[a-z0-9][a-z0-9_-]{0,31}$/.test(name) && !name.includes('__');
}

// The engine enforces its own policy. Reject likely secrets before they reach IPC.
function unsafe(value: string): boolean {
  return /[\p{Cc}\p{Cf}\p{Zl}\p{Zp}]/u.test(value)
    || /(?:^|[^a-z0-9])(?:api[-_]?key|token|secret|password|passwd|auth(?:orization)?|bearer)(?:$|[^a-z0-9])/i.test(value)
    || /(?:sk-|gh[pousr]_|github_pat_|xox[baprs]-)[\w-]{8,}/i.test(value)
    || /:\/\/[^/\s]*@/.test(value);
}

const utf8 = new TextEncoder();

function validArgs(args: unknown): args is string[] {
  return Array.isArray(args) && args.length <= 64
    && args.every(arg => typeof arg === 'string' && utf8.encode(arg).length <= 2048 && !unsafe(arg));
}

function validUrl(raw: string): boolean {
  if (utf8.encode(raw).length > 2048) return false;
  if (!/^https?:\/\/[^/]/i.test(raw) || /[?#\s\\]/.test(raw)) return false;
  try {
    const url = new URL(raw);
    if (url.username || url.password || unsafe(decodeURIComponent(raw))) return false;
    return url.protocol === 'https:' || /^(localhost|127\.0\.0\.1|\[::1\])$/.test(url.hostname);
  } catch {
    return false;
  }
}

export function validTarget(transport: McpServer['transport'], value: string): boolean {
  if (transport === 'http') return validUrl(value);
  return /^(?:\/[^/]|[a-z]:[\\/][^\\/])/i.test(value) && !unsafe(value);
}

export function serverPreview(server: Pick<McpServer, 'transport' | 'url' | 'command' | 'args'>): string | undefined {
  if (server.transport === 'http') {
    return server.url && validTarget('http', server.url) ? server.url : undefined;
  }
  const { command, args } = server;
  if (!command || !validTarget('stdio', command) || !validArgs(args)) return;
  return JSON.stringify([command, ...args]);
}

export function validToolNames(names: readonly string[]): boolean {
  return names.length <= 256 && names.every(name => /^[a-zA-Z0-9_-]{1,61}$/.test(name));
}

export function parseTools(text: string): Result<string[], 'tools'> {
  if (text.trim() === '') return ok([]);
  const names = [...new Set(text.split(',').map(name => name.trim()))];
  return validToolNames(names) ? ok(names) : err('tools');
}

type FieldError = 'name' | 'http' | 'stdio' | 'args' | 'tools';

export function parseServer(draft: McpDraft): Result<AddServer, FieldError> {
  const name = draft.name.trim();
  if (!validName(name)) return err('name');
  const target = draft.target.trim();
  if (!validTarget(draft.transport, target)) return err(draft.transport);
  const tools = parseTools(draft.tools);
  if (!tools.ok) return tools;
  const common = { name, allow_tools: tools.value, allow_chat: false } as const;
  if (draft.transport === 'http') return ok({ ...common, url: target });
  try {
    const args: unknown = JSON.parse(draft.args.trim() || '[]');
    if (!validArgs(args)) return err('args');
    return ok({ ...common, command: target, args });
  } catch {
    return err('args');
  }
}

export function presetServer(preset: McpPreset, oauth = false): AddServer | undefined {
  if ((preset.status !== 'available' && !(oauth && preset.status === 'authorization_required')) || !preset.url) return;
  const result = parseServer({ name: preset.id, transport: 'http', target: preset.url, args: '', tools: '' });
  return result.ok ? result.value : undefined;
}
