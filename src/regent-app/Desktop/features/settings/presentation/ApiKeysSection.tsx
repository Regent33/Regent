'use client';
// API Keys section — env.list rows grouped into collapsible provider panels.
// Messaging is intentionally omitted here and rendered only under Gateway.
// Every visible row keeps its
// set/replace/remove actions. Values are never displayed; only the deacon's
// masked preview. env errors render verbatim. An older deacon that omits
// `group` reports every row as 'llm', so this degrades to one flat panel.
import { type ReactNode, useEffect, useId, useRef, useState } from 'react';
import { liveKeyRows } from '../domain/liveVoice';
import { Button } from '@/shared/ui/Button';
import { Loader } from '@/shared/ui/Loader';
import { ErrorState } from '@/shared/ui/ErrorState';
import { EmptyState } from '@/shared/ui/EmptyState';
import { ChevronDownIcon } from '@/shared/ui/icons';
import { t } from '@/shared/i18n/t';
import { askedPage } from '@/shared/state/overlays';
import { Section } from '@/features/settings/presentation/primitives';
import { ApiKeyRow } from '@/features/settings/presentation/ApiKeyRow';
import { KeyMigrationBanner } from '@/features/settings/presentation/KeyMigrationBanner';
import { LocalModelsSection } from '@/features/settings/presentation/LocalModelsSection';
import { PlansSection } from '@/features/settings/presentation/PlansSection';
import { useKeyMigrations } from '@/features/settings/viewmodels/useKeyMigrations';
import {
  API_KEY_GROUPS,
  useApiKeys,
  visibleApiKeys,
  type ApiKeySectionGroup,
  type EnvKey,
} from '@/features/settings/viewmodels/useApiKeys';

export function ApiKeysSection({ onJev }: { onJev: () => void }) {
  const s = t().settings.apiKeys;
  const vm = useApiKeys();
  const migrations = useKeyMigrations(vm.refresh);
  const visibleKeys = visibleApiKeys(vm.keys);
  const local = useRef<HTMLDivElement>(null);
  // "Use this computer" asked for the models under all these keys.
  const [forLocal] = useState(() => askedPage() === 'localModels');
  useEffect(() => {
    if (!vm.loading && forLocal) local.current?.scrollIntoView();
  }, [vm.loading, forLocal]);
  const liveRows = liveKeyRows(visibleKeys);
  const heading: Record<ApiKeySectionGroup, string> = {
    llm: s.llmHeading,
    local: s.localHeading,
    search: s.searchHeading,
    speech: s.speechHeading,
    vision: s.visionHeading,
    image: s.imageHeading,
    video: s.videoHeading,
    integrations: s.integrationsHeading,
    gatekeeper: s.gatekeeperHeading,
  };
  // The credential-only caveat is about the media panels, so it belongs ON
  // them. Rendered once at the top of the page it read as a statement about
  // every key below it, including the LLM keys that DO drive a native adapter.
  const noteFor = (group: ApiKeySectionGroup): string | undefined =>
    group === 'image' || group === 'video' ? s.mediaCredentialNote : group === 'gatekeeper' ? s.gatekeeper.note : undefined;

  return (
    <Section title={s.title}>
      <KeyMigrationBanner vm={migrations} label={(name) => vm.keys.find((k) => k.name === name)?.label} />
      <PlansSection />
      {vm.loading && <Loader />}
      {vm.error !== undefined && <ErrorState description={vm.error} />}
      {vm.failed !== undefined && <p role="alert" className="py-1 text-xs text-danger">{vm.failed}</p>}
      {!vm.loading && vm.error === undefined && visibleKeys.length === 0 && <EmptyState title={s.empty} />}
      {!vm.loading &&
        vm.error === undefined &&
        API_KEY_GROUPS.map((group) => {
          const rows = visibleKeys.filter((k) => k.group === group);
          if (rows.length === 0) return undefined;
          return (
            <KeyGroupPanel
              key={group}
              title={heading[group]}
              rows={rows}
              defaultOpen={group === 'llm'}
              note={noteFor(group)}
              extra={group === 'gatekeeper' ? (
                <Button size="sm" variant="secondary" className="mt-2" onClick={onJev}>{t().settings.gatekeeper.voiceOpen}</Button>
              ) : undefined}
              savingName={vm.savingName}
              onSave={vm.save}
              onRemove={vm.remove}
            />
          );
        })}
      {!vm.loading && liveRows.length > 0 && (
        <KeyGroupPanel title={t().settings.liveVoice.title} rows={liveRows} defaultOpen={false}
          note={t().settings.liveVoice.keysNote}
          savingName={vm.savingName} onSave={vm.save} onRemove={vm.remove} />
      )}
      {/* Tall enough to reach the top before its rows are in. */}
      <div ref={local} className={forLocal ? 'min-h-[75vh]' : undefined}>
        <LocalModelsSection />
      </div>
    </Section>
  );
}

const MAX_KEY_SLOTS = 8; // mirrors the deacon's MAX_KEY_SLOTS

/** Next free numbered slot for a base key, or undefined when full/numbered. */
function nextSlotName(base: string, all: readonly EnvKey[]): string | undefined {
  if (/_\d+$/.test(base)) return undefined; // numbered rows don't nest further
  for (let n = 2; n <= MAX_KEY_SLOTS; n++) {
    const name = `${base}_${n}`;
    if (!all.some((k) => k.name === name && k.set)) return name;
  }
  return undefined;
}

function KeyGroupPanel({
  title,
  rows,
  defaultOpen,
  note,
  extra,
  savingName,
  onSave,
  onRemove,
}: {
  title: string;
  rows: readonly EnvKey[];
  defaultOpen: boolean;
  /** Caveat shown inside this panel only — see `noteFor`. */
  note?: string;
  /** Shown after the key rows. */
  extra?: ReactNode;
  savingName?: string;
  onSave: (name: string, value: string) => void;
  onRemove: (name: string) => void;
}) {
  const [open, setOpen] = useState(defaultOpen);
  // `aria-expanded` alone tells a screen reader the control is expanded but not
  // WHAT it expanded. Every panel on this page shares this one component, so
  // the association is added here once rather than per section.
  const bodyId = useId();
  return (
    <div className="mt-4 first:mt-0">
      <button
        type="button"
        aria-expanded={open}
        aria-controls={bodyId}
        onClick={() => setOpen((v) => !v)}
        className="flex w-full items-center gap-2 py-1 text-left text-sm font-semibold text-text-primary"
      >
        <ChevronDownIcon className={`size-3.5 text-text-tertiary transition-transform ${open ? '' : '-rotate-90'}`} />
        {title}
        <span className="text-xs font-normal text-text-tertiary">{rows.length}</span>
      </button>
      {open && (
        <div id={bodyId} className="mt-1">
          {note !== undefined && <p className="mb-2 text-xs leading-relaxed text-text-tertiary">{note}</p>}
          {rows
            .filter((entry) => !/_\d+$/.test(entry.name))
            .map((base) => (
              <BaseKeyRows
                key={base.name}
                base={base}
                rows={rows}
                savingName={savingName}
                onSave={onSave}
                onRemove={onRemove}
              />
            ))}
          {extra}
        </div>
      )}
    </div>
  );
}

/** One base key + its numbered slots collapsed behind a SESSIONS-style
 * chevron (default collapsed) — expand to manage the extra keys. */
function BaseKeyRows({
  base,
  rows,
  savingName,
  onSave,
  onRemove,
}: {
  base: EnvKey;
  rows: readonly EnvKey[];
  savingName?: string;
  onSave: (name: string, value: string) => void;
  onRemove: (name: string) => void;
}) {
  const s = t().settings.apiKeys;
  const [expanded, setExpanded] = useState(false);
  const numbered = rows.filter((r) => new RegExp(`^${base.name}_\\d+$`).exec(r.name) !== null);
  return (
    <>
      <ApiKeyRow
        entry={base}
        saving={savingName === base.name}
        onSave={onSave}
        onRemove={onRemove}
        addSlotName={base.set ? nextSlotName(base.name, rows) : undefined}
      />
      {numbered.length > 0 && (
        <>
          <button
            type="button"
            aria-expanded={expanded}
            className="flex cursor-pointer items-center gap-1 px-2.5 py-0.5 text-xs font-[550] text-text-tertiary hover:text-text-secondary"
            onClick={() => setExpanded((v) => !v)}
          >
            <ChevronDownIcon className={`size-3 transition-transform ${expanded ? '' : '-rotate-90'}`} />
            {numbered.length} {s.moreKeys}
          </button>
          {expanded && (
            <div className="border-l border-stroke-tertiary pl-3">
              {numbered.map((entry) => (
                <ApiKeyRow
                  key={entry.name}
                  entry={entry}
                  saving={savingName === entry.name}
                  onSave={onSave}
                  onRemove={onRemove}
                />
              ))}
            </div>
          )}
        </>
      )}
    </>
  );
}
