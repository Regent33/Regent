'use client';
import { t } from '@/shared/i18n/t';
import { Button } from '@/shared/ui/Button';
import { ConfirmDialog } from '@/shared/ui/ConfirmDialog';
import { ErrorState } from '@/shared/ui/ErrorState';
import { Loader } from '@/shared/ui/Loader';
import { findServers } from '../domain/connectorCatalog';
import { McpCatalogView } from './McpCatalogView';
import { useMcp, type McpState } from '../viewmodels/useMcp';
import { McpForm } from './McpForm';
import { McpServerRow } from './McpServerRow';
import { Section } from './primitives';

/** `query`: from a search field above the panel, where a tab already names it.
 *  Without one this is a page of Settings, and the catalog has its own search. */
export function McpPanel({ vm, query }: { vm: McpState; query?: string }) {
  const s = t().settings.mcp;
  const { catalog, pending } = vm;
  const disabled = vm.busy || !!pending;
  const servers = catalog ? findServers(catalog, query ?? '') : [];
  const panel = (
    <div className="[overflow-wrap:anywhere]">
      <div className="flex flex-wrap items-center gap-2">
        <h3 className="mr-auto text-[15px] font-[620] text-text-primary">{s.servers}</h3>
        {vm.busy && <Loader className="text-xs" />}
        {vm.cancelLogin && <><span role="status" className="text-xs text-text-secondary">{s.waiting}</span>
          <Button variant="ghost" size="sm" onClick={vm.cancelLogin}>{s.cancel}</Button></>}
        <Button size="sm" variant="ghost" disabled={disabled} onClick={vm.refresh}>{s.refresh}</Button>
        {catalog && !vm.draft && (
          <Button
            size="sm" disabled={disabled}
            onClick={() => vm.edit({ name: '', transport: 'http', target: '', args: '', tools: '' })}
          >
            {s.custom}
          </Button>
        )}
      </div>
      {vm.error && <ErrorState compact description={vm.error} />}
      {catalog?.notes?.map((note) => <p key={note} role="status" className="mt-2 text-xs text-text-secondary">{note}</p>)}
      {catalog && (
        <>
          {vm.draft && <McpForm vm={vm} draft={vm.draft} disabled={disabled} />}
          {!servers.length && !vm.draft && (
            <p className="mt-3 text-xs text-text-secondary">{catalog.servers.length ? s.noServers : s.empty}</p>
          )}
          <div className="divide-y divide-stroke-tertiary" aria-live="polite">
            {servers.map(server => (
              <McpServerRow presets={catalog.presets} edit={catalog.editable && !vm.draft ? vm.edit : undefined} vault={catalog.vault === true} focus={vm.added === server.name} oauth={catalog.oauth === true} key={server.name} server={server} disabled={disabled} request={vm.request} />
            ))}
          </div>
          <McpCatalogView query={query} edit={vm.edit} catalog={catalog} disabled={disabled || !!vm.draft} request={vm.request} />
        </>
      )}
      {pending && (
        <div className="[&_[role=alertdialog]]:max-h-[85vh] [&_[role=alertdialog]]:overflow-y-auto [&_p]:whitespace-pre-wrap">
          <ConfirmDialog {...pending} cancelLabel={s.cancel} onConfirm={vm.confirm} onCancel={vm.cancel} />
        </div>
      )}
    </div>
  );
  return query === undefined ? <Section title={s.title} description={s.description}>{panel}</Section> : panel;
}

export function McpSection() {
  const vm = useMcp();
  return <McpPanel vm={vm} />;
}
