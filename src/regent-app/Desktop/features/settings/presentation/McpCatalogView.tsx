'use client';
import { useId, useState } from 'react';
import { t } from '@/shared/i18n/t';
import { openExternal } from '@/shared/infrastructure/opener';
import { Button } from '@/shared/ui/Button';
import { ChevronDownIcon } from '@/shared/ui/icons';
import { SearchField } from '@/shared/ui/SearchField';
import { browse, lookup, setupDraft } from '../domain/connectorCatalog';
import { presetServer, type McpCatalog, type McpPreset } from '../domain/mcp';
import type { McpState } from '../viewmodels/useMcp';
import { SelectField } from './primitives';

type Props = Pick<McpState, 'request' | 'edit'> & { catalog: McpCatalog; disabled: boolean; query?: string };

export function Mark({ icon }: { icon: string }) {
  return <span className="flex size-8 shrink-0 items-center justify-center rounded-lg bg-white p-1.5 ring-1 ring-inset ring-black/5">
    <img src={'/connectors/' + icon} width="20" height="20" alt="" className="size-full object-contain" />
  </span>;
}

function Product({ preset, catalog, disabled, request, edit }: Props & { preset: McpPreset }) {
  const s = t().settings.mcp;
  const def = lookup(preset);
  const draft = setupDraft(preset);
  const params = presetServer(preset, catalog.oauth === true && !!def);
  const saved = catalog.servers.find(server => server.name === preset.id);
  const needsAuth = preset.status === 'authorization_required';
  const auth = needsAuth && catalog.oauth ? (def?.registeredClient ? s.registeredClient : s.signInRequired) : '';
  const info = def?.spends && needsAuth ? s.spends : preset.id === 'paypal' || preset.id === 'aws' || def?.takesKey ? def?.hint : draft ? (draft.transport === 'stdio' ? s.adapter : s.provideUrl) : auth;
  const unavailable = needsAuth ? s.authorization : preset.status === 'coming_later' ? s.later : s.unavailable;
  const targetMatches = saved && (preset.url ? saved.url === preset.url : saved.transport === draft?.transport);
  return (
    <li className="flex flex-wrap items-center gap-x-3 gap-y-1 py-2.5">
      {def && <Mark icon={def.icon} />}
      <div className="min-w-28 flex-1">
        <div className="text-sm font-medium text-text-primary">{preset.label}</div>
        {info && !saved && <span className="block text-xs text-text-secondary">{info}</span>}
      </div>
      {def && <button type="button" className="rounded px-1 py-1 text-xs text-text-secondary hover:text-text-primary hover:underline"
        onClick={() => openExternal(def.docs)} aria-label={s.guide + ' · ' + preset.label}>{s.guide}</button>}
      {saved ? <span className="text-xs text-text-secondary">
        {targetMatches ? (saved.status === 'connected' && preset.url ? s.connected : s.saved) : s.nameUsed}
      </span> : params ? (
        <Button variant="secondary" size="sm" disabled={disabled}
          aria-label={s.add + ' (' + preset.label + ')'}
          onClick={() => request({ method: 'add', params })}>{s.add}</Button>
      ) : draft ? (
        <Button variant="secondary" size="sm" className="min-w-[5.125rem]" disabled={disabled}
          aria-label={s.setup + ' ' + preset.label} onClick={() => edit(draft)}>{s.setup}</Button>
      ) : <span className="text-xs text-text-secondary">{unavailable}</span>}
    </li>
  );
}

export function McpCatalogView(props: Props) {
  const s = t().settings.mcp;
  const [typed, setQuery] = useState('');
  const query = props.query ?? typed;
  const [filter, setFilter] = useState('');
  const [closed, setClosed] = useState<Record<string, boolean>>({});
  const id = useId();
  const { presets } = props.catalog;
  const groups = browse(presets, query, filter);
  const count = groups.reduce((n, group) => n + group.items.length, 0);
  const options = browse(presets, '', '').map(group => ({ value: group.key, label: group.label }));
  return (
    <section className="mt-7" aria-labelledby={id}>
      <div className="flex items-center gap-2">
        <h3 id={id} className="text-[15px] font-[620] text-text-primary">{s.catalog}</h3>
        <span className="text-xs tabular-nums text-text-secondary" aria-live="polite">{count} / {presets.length}</span>
      </div>
      {!presets.length ? <p className="mt-1 text-xs text-text-secondary">{s.noPresets}</p> : <>
        <div className="mt-3 mb-2 flex flex-wrap gap-2">
          {props.query === undefined && (
            <SearchField className="min-w-0 flex-[2_1_14rem]" label={s.search} placeholder={s.search} value={query}
              onChange={event => { setQuery(event.target.value); setClosed({}); }} />
          )}
          <div className="min-w-0 flex-[1_1_12rem] [&_select]:h-9">
            <SelectField label={s.category} value={filter} options={[{ value: '', label: s.all }, ...options]}
              onChange={v => { setFilter(v); setClosed({}); }} />
          </div>
        </div>
        {!count && <div className="flex items-center justify-between py-4 text-sm text-text-secondary">
          {s.noMatches}
          {(filter || typed) && <Button size="sm" variant="ghost"
            onClick={() => { setQuery(''); setFilter(''); setClosed({}); }}>{s.clear}</Button>}
        </div>}
        {groups.map(group => (
          <div key={group.key}>
            <h4>
              <button type="button" aria-expanded={!closed[group.key]} aria-controls={id + group.key}
                onClick={() => setClosed(old => ({ ...old, [group.key]: !old[group.key] }))}
                className="flex w-full items-center gap-2 rounded-sm py-3 text-left text-sm font-semibold text-text-primary hover:text-accent">
                <ChevronDownIcon className={'size-4 text-text-secondary ' + (closed[group.key] ? '-rotate-90' : '')} />
                {group.label}
                <span className="text-xs font-normal tabular-nums text-text-secondary">{group.items.length}</span>
              </button>
            </h4>
            <ul hidden={closed[group.key]} id={id + group.key} className="pb-3 pl-6">
              {group.items.map(preset => <Product key={preset.id} {...props} preset={preset} />)}
            </ul>
          </div>
        ))}
      </>}
    </section>
  );
}
