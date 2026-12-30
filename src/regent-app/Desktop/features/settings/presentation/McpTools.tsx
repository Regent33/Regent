'use client';
// Which of a connector's tools Regent may use: a list to tick. It was a field for
// their exact names, so the owner had to look them up (2026-12-29), and one that
// was missed left Regent with a connector he couldn't use.
import { useState } from 'react';
import { t } from '@/shared/i18n/t';
import { Button } from '@/shared/ui/Button';
import { Checkbox } from '@/shared/ui/Checkbox';
import { SearchField } from '@/shared/ui/SearchField';
import { Switch } from '@/shared/ui/Switch';
import { findMcpTools, type McpChange, type McpServer, type McpTool, toolChoice } from '../domain/mcp';
import { FieldRow } from './primitives';

/** More tools than this can't be looked over at a glance, so they get a search field. */
const MANY = 15;

interface Props {
  server: McpServer;
  /** Just connected: the list stands open, to choose from at once. */
  open?: boolean;
  disabled: boolean;
  request: (change: McpChange) => void;
}

function Tick({ label, about, note, checked, some, disabled, onChange }: {
  label: string; about?: string; note?: string; checked: boolean; some?: boolean; disabled: boolean; onChange: (on: boolean) => void;
}) {
  return (
    <label className={`flex items-start gap-2.5 rounded-lg px-2 py-1.5 ${disabled ? '' : 'cursor-pointer hover:bg-hover'}`}>
      <Checkbox className="mt-1" checked={checked} some={some} disabled={disabled} onChange={onChange} />
      <span className="min-w-0">
        <span className="text-[13px] font-medium text-text-primary">{label}</span>
        {note && <span className="ml-2 text-[11px] text-text-tertiary">{note}</span>}
        {about && <span className="block text-xs text-pretty text-text-secondary">{about}</span>}
      </span>
    </label>
  );
}

export function McpTools({ server, open, disabled, request }: Props) {
  const s = t().settings.mcp;
  const find = t().board.agents;
  const { name, tools, allow_tools } = server;
  const list: readonly McpTool[] = server.tool_list?.length ? server.tool_list : tools.map((tool) => ({ name: tool, about: '', reads: false }));
  const saved = allow_tools.length === 0 ? tools : allow_tools;
  // What is on stands first, and stays there while others are ticked.
  const inOrder = [...list].sort((a, b) => Number(saved.includes(b.name)) - Number(saved.includes(a.name)));
  const [on, setOn] = useState<ReadonlySet<string>>(() => new Set(saved));
  const [typed, setTyped] = useState('');
  const shown = findMcpTools(inOrder, typed);
  const choice = toolChoice(tools, on);
  const changed = choice === undefined || choice.join() !== toolChoice(tools, new Set(saved))?.join();
  const tick = (names: readonly string[], add: boolean) =>
    setOn((now) => new Set([...now].filter((n) => add || !names.includes(n)).concat(add ? names : [])));
  if (tools.length === 0) {
    return <FieldRow label={s.allowed} description={s.toolsLater} control={<span className="font-mono text-xs text-text-tertiary">{allow_tools.join(', ')}</span>} />;
  }
  return (
    <>
      <details open={open || allow_tools.length > 0} className="py-2">
        <summary className="cursor-pointer text-[13px] font-medium text-text-primary">
          {s.allowed} <span className="font-normal text-text-secondary">· {s.toolsOn.replace('{on}', String(tools.filter((n) => on.has(n)).length)).replace('{all}', String(tools.length))}</span>
        </summary>
        <p className="mt-1 text-xs text-text-secondary">{s.toolsHint}</p>
        {list.length > MANY && (
          <SearchField className="mt-1.5" label={find.searchTools} placeholder={find.searchTools} value={typed} onChange={(event) => setTyped(event.target.value)} />
        )}
        <div role="group" aria-label={`${s.allowed} (${name})`} className="mt-1.5 max-h-80 overflow-y-auto rounded-xl border border-stroke-tertiary p-1">
          {typed.trim() === '' && (
            <>
              <Tick label={s.allTools} checked={choice?.length === 0} some={choice !== undefined} disabled={disabled} onChange={(all) => tick(tools, all)} />
              <hr className="mx-2 my-1 border-stroke-tertiary" />
            </>
          )}
          {shown.length === 0 && <p className="px-2 py-1.5 text-xs text-text-secondary">{find.noTool}</p>}
          {shown.map((tool) => (
            <Tick key={tool.name} label={tool.name} about={tool.about} note={tool.paid ? s.costs : tool.reads ? s.onlyReads : undefined}
              checked={on.has(tool.name)} disabled={disabled} onChange={(yes) => tick([tool.name], yes)} />
          ))}
        </div>
        {changed && (
          <div className="mt-2 flex items-center justify-end gap-2">
            {choice === undefined && <p role="status" className="mr-auto text-xs text-text-secondary">{s.toolsNone}</p>}
            <Button size="sm" disabled={disabled || choice === undefined} aria-label={`${s.changeTools} (${name})`}
              onClick={() => choice && request({ method: 'set', params: { name, allow_tools: choice } })}>
              {s.changeTools}
            </Button>
          </div>
        )}
      </details>
      {server.without_asking !== undefined && (
        <FieldRow label={s.trust} description={s.trustHint} control={
          <Switch label={`${s.trust} (${name})`} checked={server.without_asking} disabled={disabled}
            onChange={(without_asking) => request({ method: 'set', params: { name, without_asking } })} />
        } />
      )}
    </>
  );
}
