import { signIn } from './mcpSignIn';
import { deaconRequest } from '@/shared/infrastructure/rpc/client';
import { err, failure, ok, type Result } from '@/shared/kernel/result';
import { validName, validToolNames, type McpCatalog, type McpChange, type McpPreset, type McpServer } from '../domain/mcp';

function strings(items: unknown): items is string[] {
  return Array.isArray(items) && items.every(item => typeof item === 'string');
}

function validRevision(value: unknown): boolean {
  return typeof value === 'string' && value.trim().length > 0;
}

function validServer(value: McpServer | null): boolean {
  return typeof value?.name === 'string' && validName(value.name) && validRevision(value.revision)
    && ((value.transport === 'stdio' && value.url == null)
      || (value.transport === 'http' && value.command == null && !value.args?.length))
    && (value.url == null || typeof value.url === 'string')
    && (value.command == null || typeof value.command === 'string')
    && (value.args === undefined || strings(value.args))
    && (value.authorized === undefined || typeof value.authorized === 'boolean')
    && typeof value.status === 'string' && typeof value.enabled === 'boolean'
    && (value.without_asking === undefined || typeof value.without_asking === 'boolean')
    && (value.tool_list === undefined || (Array.isArray(value.tool_list) && value.tool_list.every(tool =>
      typeof tool?.name === 'string' && typeof tool.about === 'string' && typeof tool.reads === 'boolean'
      && (tool.paid === undefined || typeof tool.paid === 'boolean'))))
    && typeof value.allow_chat === 'boolean' && strings(value.tools) && validToolNames(value.tools)
    && strings(value.allow_tools) && validToolNames(value.allow_tools);
}

function validPreset(preset: McpPreset | null): boolean {
  return typeof preset?.id === 'string' && typeof preset.label === 'string'
    && typeof preset.status === 'string' && typeof preset.docs === 'string'
    && (preset.command === undefined || typeof preset.command === 'string')
    && (preset.args === undefined || strings(preset.args))
    && (preset.url == null || typeof preset.url === 'string');
}

function validCatalog(value: unknown): value is McpCatalog {
  const v = value as Partial<McpCatalog> | null;
  return Array.isArray(v?.servers) && v.servers.every(validServer)
    && new Set(v.servers.map(s => s.name)).size === v.servers.length
    && Array.isArray(v.presets) && v.presets.every(validPreset);
}

type Request = (method: string, params: Record<string, unknown>) => Promise<Result<unknown>>;

// Every mutation needs a matching acknowledgement. Only a fresh list supplies tool state.
export async function syncMcp(change?: McpChange, request: Request = deaconRequest, signal?: AbortSignal): Promise<Result<McpCatalog>> {
  if ((change?.method === 'connect' || change?.method === 'authorize' || change?.method === 'credential') && !validRevision(change.params.revision)) {
    return err(failure('unconfirmed', 'Missing server revision'));
  }
  let notes: readonly string[] = [];
  if (change) {
    const result = change.method === 'authorize' ? await signIn(change.params, request, signal)
      : await request(`mcp.${change.method}`, change.params);
    if (!result.ok) {
      return result.error.kind === 'rpc' ? err(failure('rejected', result.error.message)) : result;
    }
    const ack = result.value as { ok?: unknown; name?: unknown; notes?: unknown } | null;
    if (ack?.ok !== true || ack.name !== change.params.name) return err(failure('unconfirmed', 'Unconfirmed edit'));
    if (strings(ack.notes)) notes = ack.notes;
  }
  const result = await request('mcp.list', {});
  if (!result.ok) return result;
  if (!validCatalog(result.value)) return err(failure('invalid-list', 'Invalid MCP catalog'));
  return ok(notes.length > 0 ? { ...result.value, notes } : result.value);
}
