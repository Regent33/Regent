'use client';
// Messaging: the apps Regent already talks in on top, every other one it knows
// under them. Each opens its chats and its setup.
import { useState } from 'react';
import { t } from '@/shared/i18n/t';
import { useSearchParams } from '@/shared/infrastructure/router/adapter';
import { Button } from '@/shared/ui/Button';
import { ErrorState } from '@/shared/ui/ErrorState';
import { PageFrame, PageHead, Skeleton } from '@/shared/ui/PageFrame';
import { usePresence } from '@/shared/ui/usePresence';
import { useApiKeys } from '@/features/settings/viewmodels/useApiKeys';
import { useSessions } from '@/features/shell/viewmodels/useSessions';
import { chatsByApp } from '../domain/appChats';
import { gatewayFields, GATEWAY_PLATFORMS } from '../domain/platforms';
import { appLook } from './appLook';
import { AppSheet } from './AppSheet';
import { GatewayPanel } from './GatewayPanel';

export function MessagingView() {
  const s = t().messaging;
  const { sessions, loading, error } = useSessions();
  const keys = useApiKeys();
  // The status bar sends here with the app that needs something.
  const [open, setOpen] = useState(useSearchParams().get('app') ?? undefined);
  const sheet = usePresence(open);

  const chats = chatsByApp(sessions);
  const count = (id: string) => chats.get(id)?.length ?? 0;
  const isSetUp = (id: string) => {
    const platform = GATEWAY_PLATFORMS.find((p) => p.id === id);
    return platform !== undefined && !keys.loading && gatewayFields(platform, keys.keys).missing.length === 0;
  };
  const known = [...new Set([...GATEWAY_PLATFORMS.map((p) => p.id), ...chats.keys()])];
  const on = known.filter((id) => count(id) > 0 || isSetUp(id)).sort((a, b) => count(b) - count(a));
  const more = known.filter((id) => !on.includes(id));

  return (
    <PageFrame title={s.title} about={s.about}>
      <div className="mb-3">
        <GatewayPanel />
      </div>
      {error !== undefined && <ErrorState compact description={error} />}
      {loading && sessions.length === 0 ? (
        <div className="grid grid-cols-2 gap-3">
          <Skeleton className="h-17" />
          <Skeleton className="h-17" />
        </div>
      ) : (
        on.length > 0 && (
          <ul className="grid grid-cols-2 gap-3">
            {on.map((id) => {
              const { name, Icon } = appLook(id);
              return (
                <li key={id} className="flex items-center gap-3.25 rounded-xl bg-surface-raised p-3.5 shadow-[inset_0_0_0_1px_var(--stroke-secondary)]">
                  <span className="grid size-10 shrink-0 place-items-center rounded-lg bg-jet text-on-jet">
                    <Icon className="size-5.5" />
                  </span>
                  <span className="min-w-0 flex-1">
                    <b className="block truncate leading-[1.3] font-semibold text-text-primary">{name}</b>
                    <span className="block truncate text-[12.5px] text-text-secondary">{s.state(isSetUp(id), count(id))}</span>
                  </span>
                  <Button size="sm" variant="secondary" aria-label={`${s.open}: ${name}`} onClick={() => setOpen(id)}>
                    {s.open}
                  </Button>
                </li>
              );
            })}
          </ul>
        )
      )}
      <PageHead title={s.add} />
      <ul className="on-paper -mx-2.5 grid grid-cols-4 gap-x-2.5 gap-y-0.5 max-[1100px]:grid-cols-3">
        {more.map((id) => {
          const { name, Icon } = appLook(id);
          return (
            <li key={id}>
              <button
                type="button"
                className="flex w-full cursor-pointer items-center gap-2.75 rounded-md px-2.5 py-2.25 text-left font-medium text-text-secondary hover:bg-hover hover:text-text-primary"
                onClick={() => setOpen(id)}
              >
                <Icon className="size-5 shrink-0" />
                <span className="truncate">{name}</span>
              </button>
            </li>
          );
        })}
      </ul>
      {sheet.shown !== undefined && (
        <AppSheet
          id={sheet.shown}
          chats={chats.get(sheet.shown) ?? []}
          keys={keys}
          onClose={() => setOpen(undefined)}
          closing={sheet.closing}
        />
      )}
    </PageFrame>
  );
}
