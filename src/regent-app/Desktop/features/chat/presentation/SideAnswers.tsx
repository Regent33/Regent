// Answers to side questions (/btw) and short notes, just above the composer.
import { t } from '@/shared/i18n/t';
import { Wave } from '@/shared/ui/dots/Wave';
import { CloseIcon } from '@/shared/ui/icons';
import type { useSideQuestions } from '@/features/chat/viewmodels/useSideQuestions';

export function SideAnswers({ side }: { side: Pick<ReturnType<typeof useSideQuestions>, 'asides' | 'dismiss'> }) {
  if (side.asides.length === 0) return null;
  const s = t().chat.aside;
  return (
    <div className="mx-auto mb-2 w-full max-w-192 px-6">
      <div className="pop-sheet max-h-[32vh] space-y-2 overflow-auto rounded-2xl py-3 pr-3 pl-4 text-sm" aria-live="polite">
        {side.asides.map(({ id, question, answer }) => (
          <section key={id} className="flex items-start gap-3">
            <div className="min-w-0 flex-1 break-words">
              {question && <p className="text-xs text-text-tertiary">{question}</p>}
              {answer === undefined ? (
                <Wave className="my-2" />
              ) : (
                <p className="mt-0.5 whitespace-pre-wrap text-text-primary">{answer}</p>
              )}
            </div>
            <button
              type="button"
              className="grid size-6 shrink-0 cursor-pointer place-items-center rounded-sm text-text-tertiary hover:bg-hover hover:text-text-primary"
              onClick={() => side.dismiss(id)}
              aria-label={s.dismiss}
              title={s.dismiss}
            >
              <CloseIcon className="size-3.5" />
            </button>
          </section>
        ))}
      </div>
    </div>
  );
}
