'use client';
// Chat: whether you see what the model thought, and your old chats from other
// apps. The numbers about the context are on the Advanced page.
import { Loader } from '@/shared/ui/Loader';
import { ErrorState } from '@/shared/ui/ErrorState';
import { t } from '@/shared/i18n/t';
import { Section } from '@/features/settings/presentation/primitives';
import { ConfigField } from '@/features/settings/presentation/ConfigField';
import { ImportChats } from '@/features/settings/presentation/ImportChats';
import { useConfig } from '@/features/settings/viewmodels/useConfig';

export function ChatSection() {
  const s = t().settings.chat;
  const cfg = useConfig();

  return (
    <Section title={s.title} description={s.description}>
      {cfg.loading && <Loader />}
      {cfg.error !== undefined && <ErrorState description={cfg.error} />}
      {!cfg.loading && cfg.error === undefined && (
        <>
          <ConfigField
            cfg={cfg}
            path="chat.show_thinking"
            label={s.thinkingLabel}
            description={s.thinkingHint}
            applyLabel={t().settings.advanced.apply}
            control={{ kind: 'toggle', unset: true }}
          />
          {cfg.writeError !== undefined && <ErrorState compact description={cfg.writeError} />}
          {cfg.note !== undefined && <p className="mt-2 text-xs text-text-tertiary">{cfg.note}</p>}
        </>
      )}
      <ImportChats />
    </Section>
  );
}
