'use client';
// A question Regent asks inside the Regent anywhere pill: most often whether
// it may do something ("Regent wants to use computer use: …. Allow it?").
// Tap an answer, or say it: a plain yes or no while the card is up answers
// it too. Kinds with no buttons here are answered out loud.
import { t } from '@/shared/i18n/t';
import type { Question, Questionnaire, QuestionnaireAnswer } from '@/shared/kernel/questionnaire';
import { Choice } from '@/features/companion/presentation/PillParts';
import { AskText } from '@/shared/ui/AskText';

/** A prompt of more letters than this may have to be scrolled. */
const LONG = 240;

/** The pill is dark in either theme, so the shared card gets its colours here. */
const ON_GLASS = '[--text-primary:#fff] [--text-secondary:rgb(255_255_255/0.82)] [--well:rgb(0_0_0/0.28)]';

const answerTo = (q: Questionnaire, question: Question, answer: QuestionnaireAnswer['answers'][number][1]) => ({
  questionnaire_id: q.id,
  answers: [[question.id, answer] as const],
  cancelled: false,
});

export function AskCard({
  questionnaire,
  onAnswer,
  spoken = true,
}: {
  questionnaire: Questionnaire;
  onAnswer: (answer: QuestionnaireAnswer) => void;
  /** The call hears the answer too. Not for a job's question. */
  spoken?: boolean;
}) {
  const s = t().butler.companion;
  const question = questionnaire.questions[0];
  if (question === undefined) return null;
  const pick = question.kind === 'single_select' ? (question.options ?? []) : [];
  return (
    <div>
      {/* A whole command can be long: it scrolls, and never hides its end.
          Short words stay a place to drag the pill by. */}
      <div className={ON_GLASS} onPointerDown={question.prompt.length > LONG ? (e) => e.stopPropagation() : undefined}>
        <AskText prompt={question.prompt} className="max-h-40 overflow-y-auto break-words text-[13px] leading-[1.45]" />
      </div>
      {question.kind === 'confirm' && (
        <Choice
          yes={s.allow}
          no={s.deny}
          onAnswer={(yes) => onAnswer(answerTo(questionnaire, question, { kind: 'confirmed', yes }))}
        />
      )}
      {pick.length > 0 && (
        <div className="mt-2 flex flex-wrap gap-2" onPointerDown={(e) => e.stopPropagation()}>
          {pick.map((option) => (
            <button
              key={option.id}
              type="button"
              onClick={() =>
                onAnswer(answerTo(questionnaire, question, { kind: 'selected', option_ids: [option.id] }))
              }
              className="h-7 cursor-default rounded-full border border-[#F6F2EB24] bg-[#F6F2EB14] px-3.5 text-[12px] font-semibold text-[#F6F2EB]/90 transition-colors hover:bg-[#F6F2EB24] active:scale-95"
            >
              {option.label}
            </button>
          ))}
        </div>
      )}
      {spoken && (
        <p className="mt-2 text-[12px] text-[#F6F2EB]/60">
          {question.kind === 'confirm' ? s.sayYesNo : pick.length > 0 ? s.sayOrTap : s.sayAnswer}
        </p>
      )}
    </div>
  );
}
