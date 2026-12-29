'use client';
// The same question under the pill, in the pill's own look.
import { type CallKeep, decideKeep } from '@/features/butler/data/callKeep';
import { Choice, GLASS } from '@/features/companion/presentation/PillParts';
import { t } from '@/shared/i18n/t';

export function KeepBubble({ save }: { save: CallKeep }) {
  const s = t().chat.keep;
  return (
    <div role="group" aria-label={s.title} className={`w-fit max-w-full rounded-[18px] px-3.5 py-2.5 text-[13px] leading-[1.45] font-medium motion-safe:animate-[fadeIn_150ms_var(--ease-pop)] ${GLASS}`}>
      <p className="font-semibold">{s.title}</p>
      <p className="max-h-24 overflow-y-auto break-words whitespace-pre-wrap">{save.content}</p>
      <p className="mt-0.5 text-[12px] text-white/70">{save.lost ? t().butler.companion.answerLost : s.why}</p>
      <Choice yes={s.yes} no={s.no} onAnswer={(yes) => void decideKeep(yes)} />
    </div>
  );
}
