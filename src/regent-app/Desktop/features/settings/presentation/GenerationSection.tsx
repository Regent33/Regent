'use client';
// Who makes pictures, AI video clips and sound, and with which model:
// `generation:` in config.yaml, the same one `regent generation` writes. Nothing is chosen for
// the owner; until they do, Regent asks. The key rows are the API Keys ones.
import { ApiKeyRow } from '@/features/settings/presentation/ApiKeyRow';
import { ConfigField } from '@/features/settings/presentation/ConfigField';
import { FieldRow, Section, SelectField } from '@/features/settings/presentation/primitives';
import { type ApiKeysState, useApiKeys } from '@/features/settings/viewmodels/useApiKeys';
import { type ConfigState, useConfig } from '@/features/settings/viewmodels/useConfig';
import { type GenerationServer, useGenerationServers } from '@/features/settings/viewmodels/useGenerationServers';
import { t } from '@/shared/i18n/t';
import { Button } from '@/shared/ui/Button';
import { ErrorState } from '@/shared/ui/ErrorState';
import { Loader } from '@/shared/ui/Loader';

type Medium = 'image' | 'video' | 'audio';
type Own = 'comfyui' | 'webui' | 'localai';
type Provider = '' | 'openrouter' | 'openai' | 'chatgpt' | 'higgsfield' | Own | 'custom';

const PROVIDERS: Record<Medium, readonly Provider[]> = {
  image: ['', 'openrouter', 'openai', 'chatgpt', 'higgsfield', 'comfyui', 'webui', 'localai', 'custom'],
  video: ['', 'openrouter', 'higgsfield', 'comfyui', 'localai'],
  audio: ['', 'comfyui', 'localai'],
};
/** Where each one that has an address of its own usually is. */
const ADDRESS: Record<string, string> = {
  comfyui: 'http://127.0.0.1:8188',
  webui: 'http://127.0.0.1:7860',
  localai: 'http://127.0.0.1:8080',
  custom: 'http://127.0.0.1:7860/v1',
};
const KEY: Record<string, string> = {
  openrouter: 'OPENROUTER_API_KEY',
  openai: 'OPENAI_API_KEY',
  higgsfield: 'HIGGSFIELD_API_KEY',
};

/** Written whole: a model belongs to the provider it was chosen for. */
export function pickProvider(cfg: ConfigState, medium: Medium, provider: string) {
  cfg.set(`generation.${medium}`, { provider, model: '' });
}

export function GenerationSection() {
  const s = t().settings.generation;
  const cfg = useConfig();
  const keys = useApiKeys();
  const error = cfg.error ?? cfg.writeError ?? keys.error;
  const local = useGenerationServers(JSON.stringify(cfg.get('generation') ?? null));
  return (
    <Section title={s.title} description={s.description}>
      {cfg.loading && <Loader />}
      {error !== undefined && <ErrorState compact description={error} />}
      {!cfg.loading && cfg.error === undefined && <GenerationPanel cfg={cfg} keys={keys} local={local} />}
    </Section>
  );
}

export interface LocalServers {
  readonly servers: readonly GenerationServer[];
  readonly refresh: () => void;
}

export function GenerationPanel({ cfg, keys, local }: { cfg: ConfigState; keys: ApiKeysState; local: LocalServers }) {
  const s = t().settings.generation;
  const chosen = (medium: Medium) => String(cfg.get(`generation.${medium}.provider`) ?? '');
  const needed = new Set([KEY[chosen('image')], KEY[chosen('video')]]);
  const rows = [...needed].flatMap((name) => keys.keys.find((k) => k.name === name) ?? []);
  return (
    <>
      {(['image', 'video', 'audio'] as const).map((medium) => (
        <MediumFields key={medium} cfg={cfg} medium={medium} provider={chosen(medium)} local={local} />
      ))}
      {rows.length > 0 && <h3 className="mt-6 text-[15px] font-[620] text-text-primary">{s.keysTitle}</h3>}
      {rows.map((entry) => (
        <ApiKeyRow
          key={entry.name}
          entry={entry}
          saving={keys.savingName === entry.name}
          onSave={keys.save}
          onRemove={keys.remove}
        />
      ))}
    </>
  );
}

function MediumFields({
  cfg,
  medium,
  provider,
  local,
}: {
  cfg: ConfigState;
  medium: Medium;
  provider: string;
  local: LocalServers;
}) {
  const s = t().settings.generation;
  const path = `generation.${medium}`;
  const own = provider in s.own ? s.own[provider as Own] : undefined;
  const server = local.servers.find((one) => one.provider === provider);
  return (
    <section aria-label={s[medium]} className="mt-6 first:mt-0">
      <h3 className="text-[15px] font-[620] text-text-primary">{s[medium]}</h3>
      <FieldRow
        label={s.provider}
        control={
          <SelectField
            label={`${s.provider}: ${s[medium]}`}
            value={provider}
            options={PROVIDERS[medium].map((value) => ({ value, label: s.providers[value] }))}
            disabled={cfg.savingPath === path}
            onChange={(next) => pickProvider(cfg, medium, next)}
          />
        }
      />
      {server !== undefined && (
        <div role="status" className="flex flex-wrap items-center justify-between gap-2 py-1 text-xs text-text-secondary">
          <span>{server.running ? s.running.replace('{address}', server.base_url) : `${s.notRunning} ${server.start}`}</span>
          <Button size="sm" variant="ghost" onClick={local.refresh}>{s.checkAgain}</Button>
        </div>
      )}
      {/* The fields keep a draft of their own, so each provider gets fresh ones. */}
      {provider === 'chatgpt' && <p className="py-1 text-[13px] text-text-secondary">{s.planHint}</p>}
      {provider !== '' && provider !== 'chatgpt' && (
        <ConfigField
          key={`${provider}-model`}
          cfg={cfg}
          path={`${path}.model`}
          label={own?.model ?? s.model}
          description={own?.modelHint ?? s.modelHint}
          applyLabel={s.apply}
          control={{
            kind: 'text',
            placeholder: own ? server?.choices[0] && s.example.replace('{name}', server.choices[0]) : s.modelPlaceholder,
            suggestions: server?.choices,
          }}
        />
      )}
      {provider in ADDRESS && (
        <ConfigField
          key={`${provider}-address`}
          cfg={cfg}
          path={`${path}.base_url`}
          label={s.address}
          description={own?.addressHint ?? s.addressHint}
          applyLabel={s.apply}
          control={{ kind: 'text', placeholder: ADDRESS[provider] }}
        />
      )}
    </section>
  );
}
