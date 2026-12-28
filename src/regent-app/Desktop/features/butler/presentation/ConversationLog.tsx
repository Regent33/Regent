'use client';
// Butler's Conversation window: who said what this call, as captions.
import { t } from '@/shared/i18n/t';
import { type CaptionEntry, captionText } from '@/features/butler/domain/phase';

export function ConversationLog({ log }: { log: readonly CaptionEntry[] }) {
  const s = t().butler.windows;
  if (log.length === 0) return <p className="text-xs text-text-tertiary">{s.conversationEmpty}</p>;
  return (
    <div className="flex flex-col gap-2">
      {log.map((entry, i) => (
        <p key={i} className="text-xs leading-relaxed">
          <span className="font-semibold text-text-tertiary">
            {entry.who === 'you' ? s.you : t().settings.about.name}
          </span>{' '}
          <span className="whitespace-pre-wrap break-words text-text-secondary">{captionText(entry.text)}</span>
        </p>
      ))}
    </div>
  );
}
