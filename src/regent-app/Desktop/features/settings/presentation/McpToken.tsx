'use client';
import { t } from '@/shared/i18n/t';
import { Button } from '@/shared/ui/Button';
import type { McpServer, McpChange } from '../domain/mcp';

interface Props {
  server: McpServer;
  disabled: boolean;
  request: (change: McpChange) => void;
}

export function McpToken({ server, disabled, request }: Props) {
  const s = t().settings.mcp;
  const trello = server.name === 'trello' && server.transport === 'stdio';
  if (server.enabled || (!trello && server.transport !== 'http')) return null;
  const field = (key: string, label: string) => (
    <label className="flex flex-col gap-1 text-xs text-text-secondary">
      {label}
      <input type="password" name={key} autoComplete="new-password" spellCheck={false}
        className="min-w-0 rounded-md bg-well px-2.5 py-1.5 text-[13.5px] text-text-primary shadow-[inset_0_0_0_1px_var(--stroke-secondary)] focus:shadow-[inset_0_0_0_1px_var(--accent)]"
        maxLength={16384} required disabled={disabled} />
    </label>
  );
  return (
    <details className="mt-2 text-xs text-text-secondary">
      <summary className="cursor-pointer py-1">{trello ? s.trelloKeys : s.bearer}</summary>
      <p>{s.tokenHelp}</p>
      <form className="mt-2 flex flex-col gap-2" onSubmit={event => {
        event.preventDefault();
        const fields = new FormData(event.currentTarget);
        const token = String(fields.get('token') ?? '').trim();
        const apiKey = String(fields.get('api_key') ?? '').trim();
        if (!token || (trello && !apiKey)) return;
        event.currentTarget.reset();
        request({ method: 'credential', params: { name: server.name, revision: server.revision,
          credential: { token, ...(trello ? { api_key: apiKey } : {}) } } });
      }}>
        {trello && field('api_key', s.trelloKey)}
        {field('token', trello ? s.trelloToken : s.bearer)}
        <Button type="submit" size="sm" variant="secondary" disabled={disabled} className="self-start">
          {s.saveToken}
        </Button>
      </form>
    </details>
  );
}
