'use client';
// Gateway: the same switch as on the Messaging page, and every messaging key in
// one list. They are env.list's "messaging" group, shown here and in Messaging
// only, so that the API Keys page doesn't have them a third time. Writes use
// env.set/env.unset and return masked values only.
import { GatewayPanel } from '@/features/messaging/presentation/GatewayPanel';
import { Loader } from '@/shared/ui/Loader';
import { ErrorState } from '@/shared/ui/ErrorState';
import { EmptyState } from '@/shared/ui/EmptyState';
import { t } from '@/shared/i18n/t';
import { useRouter } from '@/shared/infrastructure/router/adapter';
import { Button } from '@/shared/ui/Button';
import { Section } from '@/features/settings/presentation/primitives';
import { ApiKeyRow } from '@/features/settings/presentation/ApiKeyRow';
import { useApiKeys } from '@/features/settings/viewmodels/useApiKeys';

export function GatewaySection() {
  const s = t().settings.gateway;
  const vm = useApiKeys();
  const router = useRouter();
  // Base rows only — numbered multi-key slots stay an API Keys page affair.
  const platforms = vm.keys.filter((key) => key.group === 'messaging' && !/_\d+$/.test(key.name));

  return (
    <Section title={s.title} description={s.description}>
      <div className="mb-4">
        <GatewayPanel />
      </div>
      <Button size="sm" variant="secondary" onClick={() => router.push('/messaging')}>
        {s.openPage}
      </Button>
      {vm.loading && <Loader />}
      {vm.error !== undefined && <ErrorState description={vm.error} />}
      {!vm.loading && vm.error === undefined && platforms.length === 0 && <EmptyState title={s.empty} />}
      {!vm.loading && vm.error === undefined && platforms.length > 0 && (
        <details className="mt-4">
          <summary className="cursor-pointer text-[13.5px] font-[580] text-text-primary">{s.allKeys}</summary>
          {platforms.map((key) => (
            <ApiKeyRow
              key={key.name}
              entry={key}
              saving={vm.savingName === key.name}
              onSave={vm.save}
              onRemove={vm.remove}
            />
          ))}
        </details>
      )}
      <p className="mt-3 text-xs text-text-tertiary">{s.note}</p>
    </Section>
  );
}
