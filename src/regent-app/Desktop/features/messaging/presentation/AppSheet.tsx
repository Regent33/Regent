'use client';
// One messaging app: the chats that came in over it, and its setup.
import { useRouter } from '@/shared/infrastructure/router/adapter';
import { t } from '@/shared/i18n/t';
import { ErrorState } from '@/shared/ui/ErrorState';
import { Overlay, Pane } from '@/shared/ui/Overlay';
import { Skeleton } from '@/shared/ui/PageFrame';
import { useEscape } from '@/shared/ui/useEscape';
import type { useApiKeys } from '@/features/settings/viewmodels/useApiKeys';
import type { SessionRow } from '@/features/shell/viewmodels/useSessions';
import { GATEWAY_PLATFORMS } from '../domain/platforms';
import { appLook } from './appLook';
import { PlatformSetup } from './PlatformSetup';

export function AppSheet({ id, chats, keys, onClose, closing }: {
  id: string;
  chats: readonly SessionRow[];
  keys: ReturnType<typeof useApiKeys>;
  onClose: () => void;
  closing: boolean;
}) {
  const s = t().messaging;
  const router = useRouter();
  const { name, Icon } = appLook(id);
  const platform = GATEWAY_PLATFORMS.find((p) => p.id === id);
  useEscape(onClose);
  return (
    <Overlay small label={name} closeLabel={t().shell.titlebar.close} onClose={onClose} closing={closing}>
      <Pane className="m-2 overflow-y-auto! px-6 pt-5 pb-6">
        <h2 className="flex items-center gap-2.5 pr-10 text-xl font-[620] tracking-[-0.015em] text-text-primary">
          <Icon className="size-5.5" />
          {name}
        </h2>
        {chats.length > 0 && (
          <ul className="-mx-2.5 mt-4">
            {chats.map((chat) => (
              <li key={chat.id}>
                <button
                  type="button"
                  className="flex w-full cursor-pointer items-baseline gap-3 rounded-md px-2.5 py-2 text-left hover:bg-hover"
                  onClick={() => router.push(`/?id=${encodeURIComponent(chat.id)}`)}
                >
                  <span className="min-w-0 flex-1 truncate text-[13.5px] font-medium text-text-primary">
                    {chat.title ?? chat.id.replace(/^sess_/, '').slice(0, 8)}
                  </span>
                  {chat.messageCount !== undefined && (
                    <span className="shrink-0 text-xs text-text-tertiary">{s.messages(chat.messageCount)}</span>
                  )}
                </button>
              </li>
            ))}
          </ul>
        )}
        {platform !== undefined && (
          <section className="mt-4">
            {chats.length > 0 && <h3 className="text-[15px] font-[620] text-text-primary">{s.setup}</h3>}
            {keys.error !== undefined ? (
              <ErrorState compact description={keys.error} />
            ) : keys.loading ? (
              <Skeleton className="mt-3 h-24" />
            ) : (
              <PlatformSetup platform={platform} vm={keys} />
            )}
          </section>
        )}
      </Pane>
    </Overlay>
  );
}
