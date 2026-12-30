'use client';
// Chat: what a message does while Regent works, whether you see what the model
// thought, and your old chats from other apps. The numbers about the context are on the Advanced page.
import { Loader } from '@/shared/ui/Loader';
import { ErrorState } from '@/shared/ui/ErrorState';
import { t } from '@/shared/i18n/t';
import { FieldRow, Section } from '@/features/settings/presentation/primitives';
import { ConfigField } from '@/features/settings/presentation/ConfigField';
import { ImportChats } from '@/features/settings/presentation/ImportChats';
import { useConfig } from '@/features/settings/viewmodels/useConfig';
import { Segmented } from '@/shared/ui/Segmented';

export function ChatSection() {
  const s = t().settings.chat;
  const w = t().chat.waiting;
  const cfg = useConfig();

  return (
    <Section title={s.title} description={s.description}>
      {cfg.loading && <Loader />}
      {cfg.error !== undefined && <ErrorState description={cfg.error} />}
      {!cfg.loading && cfg.error === undefined && (
        <>
          <FieldRow
            label={s.busyLabel}
            description={s.busyHint}
            control={
              <Segmented
                label={s.busyLabel}
                options={[{ id: 'interrupt', label: w.interrupt }, { id: 'queue', label: w.queue }]}
                value={cfg.get('chat.while_busy') === 'queue' ? 'queue' : 'interrupt'}
                onChange={(next) => cfg.set('chat.while_busy', next)}
              />
            }
          />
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
