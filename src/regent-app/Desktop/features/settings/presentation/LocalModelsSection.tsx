'use client';
// Local models: the servers you run on this PC (local Ollama, llama.cpp,
// LM Studio, vLLM, LiteLLM), beside the API keys because they need none. The
// deacon probes each one; a row shows its URL, whether it answers, and its
// models, and saves a custom base URL through config.set. Saving an un-added
// server adds it to config, so the Model page can pick it.
import { type ReactNode, useEffect, useState } from 'react';
import { Button } from '@/shared/ui/Button';
import { Loader } from '@/shared/ui/Loader';
import { ErrorState } from '@/shared/ui/ErrorState';
import { t } from '@/shared/i18n/t';
import { openExternal } from '@/shared/infrastructure/opener';
import { FieldRow, TextInput } from '@/features/settings/presentation/primitives';
import { isBaseUrl, localStatus, type LocalServer } from '@/features/settings/domain/localServers';
import { useLocalServers, type LocalServersState } from '@/features/settings/viewmodels/useLocalServers';

/** A status sentence with its `commands` shown as selectable code. */
export function withCode(text: string | undefined): ReactNode {
  if (text === undefined) return undefined;
  return text.split('`').map((part, i) =>
    i % 2 === 1 ? (
      <code key={i} className="select-text rounded bg-hover px-1 font-mono text-[11px] text-text-primary">
        {part}
      </code>
    ) : (
      part
    ),
  );
}

export function LocalModelsSection() {
  return <LocalModelsPanel vm={useLocalServers()} />;
}

const OLLAMA = 'https://ollama.com/download';

/** The panel on a given state (the dev fixture renders it on made-up data). */
export function LocalModelsPanel({ vm }: { vm: LocalServersState }) {
  const w = t().settings.localModels;
  if (!vm.loading && vm.servers.length === 0 && vm.error === undefined) return null;
  // What runs right now can be used right now. The rest is for who knows it.
  const inUse = (s: LocalServer) => s.running || s.provider !== undefined;
  const shown = vm.servers.filter((s) => inUse(s) || s.kind === 'ollama').toSorted((a, b) => Number(b.running) - Number(a.running));
  const others = vm.servers.filter((s) => !shown.includes(s));
  return (
    <div className="mt-6 border-t border-stroke-tertiary pt-4">
      <div className="flex items-center gap-2">
        <h3 className="text-[15px] font-[620] text-text-primary">{w.title}</h3>
        <span className="rounded-full border border-stroke-secondary px-2 py-0.5 text-[10px] font-medium text-text-secondary">
          {w.noKey}
        </span>
        <Button size="sm" variant="ghost" className="ml-auto" onClick={vm.refresh} disabled={vm.loading}>
          {vm.loading ? w.checking : w.refresh}
        </Button>
      </div>
      <p className="mt-1 text-xs leading-relaxed text-text-tertiary">{w.hint}</p>
      {vm.error !== undefined && <ErrorState compact description={vm.error} />}
      {vm.loading && vm.servers.length === 0 ? (
        <Loader />
      ) : (
        <div className="mt-2">
          {!vm.servers.some(inUse) && (
            <>
              <ol className="mt-3 mb-3 list-decimal space-y-1.5 pl-5 text-[13.5px] text-text-primary">
                {w.steps.map((step) => (
                  <li key={step}>{step}</li>
                ))}
              </ol>
              <Button size="sm" variant="secondary" onClick={() => openExternal(OLLAMA)}>
                {w.getOllama}
              </Button>
            </>
          )}
          {shown.map((s) => (
            <ServerRow key={s.kind} server={s} vm={vm} />
          ))}
          {others.length > 0 && (
            <details className="mt-3">
              <summary className="cursor-pointer text-[13.5px] font-[580] text-text-primary">{w.others}</summary>
              {others.map((s) => (
                <ServerRow key={s.kind} server={s} vm={vm} />
              ))}
            </details>
          )}
        </div>
      )}
    </div>
  );
}

function ServerRow({ server, vm }: { server: LocalServer; vm: LocalServersState }) {
  const w = t().settings.localModels;
  const [url, setUrl] = useState(server.baseUrl);
  // A re-probe may report a URL moved elsewhere (the terminal, another window).
  useEffect(() => setUrl(server.baseUrl), [server.baseUrl]);
  const status = localStatus(server);
  const dirty = url.trim() !== server.baseUrl;
  const saving = vm.saving === server.kind;
  // Un-added: one click adds it at the URL shown. Added: Save moves the URL.
  const whole = isBaseUrl(url);
  const armed = whole && (dirty || server.provider === undefined) && !saving;
  const description = (
    <>
      <span className={server.running ? 'text-text-secondary' : undefined}>
        {withCode(status) ?? `${w.models(server.models.length)}: ${server.models.slice(0, 3).join(', ')}${server.models.length > 3 ? '…' : ''}`}
      </span>
      {server.provider !== undefined && (
        <span className="ml-1 text-text-tertiary">· {w.added}</span>
      )}
      {!whole && (
        <span role="alert" className="block text-danger">
          {w.badAddress}
        </span>
      )}
    </>
  );
  return (
    <FieldRow
      label={server.label}
      description={description}
      control={
        <div className="flex items-center gap-2">
          <TextInput label={`${server.label} ${w.baseUrlLabel}`} value={url} onChange={setUrl} disabled={saving} replaces />
          <Button size="sm" variant="secondary" disabled={!armed} onClick={() => void vm.use(server, url)}>
            {saving ? <Loader /> : server.provider === undefined ? w.add : w.save}
          </Button>
          {server.provider !== undefined && (
            <Button size="sm" variant="ghost" aria-label={`${t().settings.apiKeys.remove} ${server.label}`} disabled={saving} onClick={() => void vm.remove(server)}>
              {t().settings.apiKeys.remove}
            </Button>
          )}
        </div>
      }
    />
  );
}
