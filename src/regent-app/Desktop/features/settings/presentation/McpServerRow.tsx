'use client';
import { useEffect, useRef, useState } from 'react';
import { savedBrand } from '../domain/connectorCatalog';
import { McpToken } from './McpToken';
import { Mark } from './McpCatalogView';
import { t } from '@/shared/i18n/t';
import { Button } from '@/shared/ui/Button';
import { ErrorState } from '@/shared/ui/ErrorState';
import { Switch } from '@/shared/ui/Switch';
import { parseTools, serverPreview, type McpChange, type McpServer, type McpPreset } from '../domain/mcp';
import { FieldRow, TextInput } from './primitives';

interface RowProps {
  presets?: readonly McpPreset[];
  oauth?: boolean;
  edit?: import('../viewmodels/useMcp').McpState['edit'];
  vault?: boolean;
  focus?: boolean;
  server: McpServer;
  disabled: boolean;
  request: (change: McpChange) => void;
}

function ToolAccess({ server, disabled, request }: RowProps) {
  const s = t().settings.mcp;
  const { name, allow_tools } = server;
  const [draft, setDraft] = useState(allow_tools.join(', '));
  const parsed = parseTools(draft);
  const changed = parsed.ok && parsed.value.join(',') !== allow_tools.join(',');
  return (
    <form onSubmit={event => {
      event.preventDefault();
      if (changed && parsed.ok) request({ method: 'set', params: { name, allow_tools: parsed.value } });
    }}>
      <FieldRow
        label={s.allowed}
        description={s.toolsHint}
        control={
          <div className="flex items-center gap-2">
            <TextInput
              label={`${s.allowed} (${name})`} placeholder={s.toolsExample} value={draft}
              onChange={setDraft} disabled={disabled}
            />
            <Button type="submit" size="sm" variant="secondary" className="shrink-0"
              aria-label={`${s.changeTools} (${name})`} disabled={disabled || !changed}>
              {s.changeTools}
            </Button>
          </div>
        }
      />
      {!parsed.ok && <ErrorState compact description={s.invalid.tools} />}
    </form>
  );
}

function statusLabel(server: McpServer): string {
  const s = t().settings.mcp;
  switch (server.status) {
    case 'connected': return s.connected;
    case 'disconnected': return s.disconnected;
    case 'reconnect_required': return s.reconnectRequired;
    default: return s.unknown;
  }
}

export function McpServerRow({ server, disabled, request, oauth, vault, focus, edit, presets }: RowProps) {
  const [clientId, setClientId] = useState('');
  const brand = savedBrand(server, presets ?? []);
  const ref = useRef<HTMLElement>(null);
  useEffect(() => {
    if (focus) ref.current?.scrollIntoView({ block: 'nearest' });
  }, [focus]);
  const s = t().settings.mcp;
  const { name, tools, enabled } = server;
  const preview = serverPreview(server);
  const login = oauth && !enabled && preview?.startsWith('https://') && brand?.status !== 'available';
  const needsId = !!brand?.registeredClient;
  const reconnect = server.status === 'reconnect_required';
  const count = tools.length === 1 ? s.tool : s.tools.replace('{count}', String(tools.length));
  const action = (method: 'connect' | 'disconnect' | 'remove', label: string) => (
    <Button
      variant={method === 'remove' ? 'ghost' : 'secondary'}
      size="sm" disabled={disabled} aria-label={`${label} ${name}`}
      onClick={() => request(method === 'connect'
        ? { method, params: { name, revision: server.revision } }
        : { method, params: { name } })}
    >
      {label}
    </Button>
  );
  return (
    <section ref={ref} aria-label={name} className="py-4">
      <div className="flex flex-wrap items-center justify-between gap-2">
        {brand && <Mark icon={brand.icon} />}
        <div className="mr-auto">
          <h4 className="text-sm font-semibold text-text-primary">{brand ? brand.label + (brand.id === name ? '' : ' (' + name + ')') : name}</h4>
          <p className="mt-0.5 text-xs text-text-secondary">
            {server.authorized && !enabled ? s.signedIn : statusLabel(server)} · {server.transport === 'http' ? s.http : s.stdio}, {count}
          </p>
        </div>
        <div className="flex flex-wrap gap-1">
          {login && (
            <Button variant="secondary" size="sm" disabled={disabled || (needsId && !clientId.trim())} aria-label={s.signIn + ' ' + name}
              onClick={() => request({ method: 'authorize', params: {
                name, revision: server.revision, ...(clientId.trim() ? { client_id: clientId.trim() } : {}),
              } })}>
              {server.authorized ? s.reauthorize : s.signIn}
            </Button>
          )}
          {preview && (!enabled || reconnect) && (!login || !brand || server.authorized || brand.id === 'firecrawl') && action('connect', reconnect ? s.reconnect : s.connect)}
          {(enabled || server.authorized) && action('disconnect', s.disconnect)}
          {edit && preview && <Button size="sm" variant="secondary" disabled={disabled}
            aria-label={s.edit + ' ' + name} onClick={() => edit({
              name, original: { name, revision: server.revision }, transport: server.transport,
              target: server.url ?? server.command ?? '', args: JSON.stringify(server.args ?? []),
              tools: server.allow_tools.join(', '),
            })}>{s.edit}</Button>}
          {action('remove', s.remove)}
        </div>
      </div>
      {preview
        ? <bdi className="mt-1 block break-all font-mono text-xs text-text-secondary">{server.transport === 'http' ? server.url : server.command}</bdi>
        : <ErrorState compact description={s.unsafeTarget} />}
      {login && (
        <details open={needsId && !server.authorized} className="mt-2 text-xs text-text-secondary">
          <summary className="cursor-pointer py-1">{s.clientId}</summary>
          <p className="mb-2">{needsId ? s.clientRequired : s.clientHint}</p>
          <TextInput label={s.clientId} placeholder={s.clientId} value={clientId} disabled={disabled} onChange={setClientId} />
        </details>
      )}
      {vault && preview && brand?.status !== 'available' &&
        <McpToken server={server} disabled={disabled} request={request} />}
      {tools.length > 0 && (
        <details className="mt-2 text-xs text-text-secondary">
          <summary className="cursor-pointer py-1">{s.discovered}</summary>
          <p className="max-h-40 overflow-y-auto font-mono">{tools.join(', ')}</p>
        </details>
      )}
      <ToolAccess key={server.allow_tools.join(',')} server={server} disabled={disabled || !preview} request={request} />
      <FieldRow
        label={s.chat} description={s.chatHint}
        control={
          <Switch
            label={`${s.chat} (${name})`}
            checked={server.allow_chat}
            disabled={disabled || (!preview && !server.allow_chat)}
            onChange={allow_chat => request({ method: 'set', params: { name, allow_chat } })}
          />
        }
      />
    </section>
  );
}
