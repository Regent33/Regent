'use client';
// API Keys section — env.list rows grouped into collapsible provider panels.
// Messaging is intentionally omitted here and rendered only under Gateway.
// Every visible row keeps its
// set/replace/remove actions. Values are never displayed; only the deacon's
// masked preview. env errors render verbatim. An older deacon that omits
// `group` reports every row as 'llm', so this degrades to one flat panel.
import { useEffect, useRef, useState } from 'react';
import { liveKeyRows } from '../domain/liveVoice';
import { Button } from '@/shared/ui/Button';
import { Loader } from '@/shared/ui/Loader';
import { ErrorState } from '@/shared/ui/ErrorState';
import { EmptyState } from '@/shared/ui/EmptyState';
import { t } from '@/shared/i18n/t';
import { askedPage } from '@/shared/state/overlays';
import { Section } from '@/features/settings/presentation/primitives';
import { KeyGroupPanel, KeyRows } from '@/features/settings/presentation/KeyGroup';
import { KeyMigrationBanner } from '@/features/settings/presentation/KeyMigrationBanner';
import { LocalModelsSection } from '@/features/settings/presentation/LocalModelsSection';
import { PlansSection } from '@/features/settings/presentation/PlansSection';
import { useKeyMigrations } from '@/features/settings/viewmodels/useKeyMigrations';
import {
  API_KEY_GROUPS,
  isPlanKey,
  useApiKeys,
  visibleApiKeys,
  type ApiKeySectionGroup,
} from '@/features/settings/viewmodels/useApiKeys';

export function ApiKeysSection({ onJev }: { onJev: () => void }) {
  const s = t().settings.apiKeys;
  const vm = useApiKeys();
  const migrations = useKeyMigrations(vm.refresh);
  const known = visibleApiKeys(vm.keys);
  // With the subscriptions, not among the providers one pays by the word.
  const planKeys = known.filter((key) => isPlanKey(key.name));
  const visibleKeys = known.filter((key) => !isPlanKey(key.name));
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
      <PlansSection owned={planKeys.some((key) => key.set)}>
        {planKeys.length > 0 && <KeyRows rows={planKeys} savingName={vm.savingName} onSave={vm.save} onRemove={vm.remove} />}
      </PlansSection>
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
