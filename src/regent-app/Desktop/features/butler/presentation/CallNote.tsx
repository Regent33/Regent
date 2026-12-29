'use client';
// What stands where the words would: a question Regent asks and waits for (the
// microphone stays on: answering aloud works too), a wait, or a problem.
import { t } from '@/shared/i18n/t';
import type { Questionnaire, QuestionnaireAnswer } from '@/shared/kernel/questionnaire';
import { ErrorState } from '@/shared/ui/ErrorState';
import { QuestionCard } from '@/shared/ui/question/QuestionCard';

export function CallNote({ question, onAnswer, error, warming, failed }: {
  question: Questionnaire | null;
  onAnswer: (answer: QuestionnaireAnswer) => void;
  error: string;
  /** The voice is still loading: a wait, not a problem. */
  warming: boolean;
  /** The call never began. */
  failed: boolean;
}) {
  if (question !== null) {
    return (
      <div data-words className="call-card pop-spring pop-sheet">
        <QuestionCard key={question.id} questionnaire={question} onRespond={onAnswer} />
      </div>
    );
  }
  if (warming) {
    return (
      <p data-line role="status" className="you">
        <span className="shimmer-text">{t().butler.warming}</span>
      </p>
    );
  }
  return (
    <div data-words className="call-card pop-sheet">
      <ErrorState compact={!failed} description={error} />
    </div>
  );
}
