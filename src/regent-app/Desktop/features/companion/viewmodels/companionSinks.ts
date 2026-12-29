// Regent anywhere's pill state, and the sinks a turn reports into. Split from
// useCompanion (file-size rule).
import type { Dispatch, SetStateAction } from 'react';
import { sendQuestionAnswer } from '@/features/butler/data/callAnswer';
import { type CallJob, jobAway, watchJobs } from '@/features/butler/data/callJobs';
import type { CallSinks } from '@/features/butler/data/callTypes';
import type { ContentItem } from '@/features/butler/domain/content';
import { t } from '@/shared/i18n/t';
import { type PresentSpec, extractPresentSpec, stripPresentTail } from '@/shared/diagram/presentSpec';
import type { Questionnaire, QuestionnaireAnswer } from '@/shared/kernel/questionnaire';

/** `following`: an answer is done and the mic waits for the next question.
 * `consent`: the first hold, asking whether Regent may hear and read the
 * screen; nothing is recorded until it's answered. */
export type CompanionPhase =
  | 'idle'
  | 'consent'
  | 'listening'
  | 'typing'
  | 'thinking'
  | 'speaking'
  | 'following';
export interface CompanionState {
  readonly phase: CompanionPhase;
  readonly at: { readonly x: number; readonly y: number };
  readonly heard: string;
  readonly caption: string;
  /** The figure or diagram Regent drew for this answer (the widget). */
  readonly spec: PresentSpec | null;
  /** The picture, video or 3D model it is showing for this answer. */
  readonly media: ContentItem | null;
  /** A question Regent is waiting on, usually whether it may act. */
  readonly question: Questionnaire | null;
  readonly error: string | null;
  readonly level: number;
  /** The background jobs at work that a call began. */
  readonly jobs: readonly CallJob[];
}

/** What the pill's controls do: end (Esc), send a typed question, answer
 * the consent card, answer a question Regent is waiting on. */
export interface CompanionActions {
  close: () => void;
  typeQuestion: () => void;
  submit: (text: string) => void;
  answer: (allowed: boolean) => void;
  reply: (answer: QuestionnaireAnswer) => void;
  /** The answer to a question one of the jobs waits on. */
  answerJob: (answer: QuestionnaireAnswer) => void;
  hideMedia: () => void;
}

export const IDLE: CompanionState = {
  phase: 'idle',
  at: { x: 0, y: 0 },
  heard: '',
  caption: '',
  spec: null,
  media: null,
  question: null,
  error: null,
  level: 0,
  jobs: [],
};

/** Keeps the jobs under the pill up to date. Returns what ends it. */
export const jobsUnderPill = (setState: Dispatch<SetStateAction<CompanionState>>, open: () => boolean, tell: (text: string) => boolean) =>
  watchJobs({ open, tell, away: jobAway, onJobs: (jobs) => setState((s) => (s.jobs.length + jobs.length === 0 ? s : { ...s, jobs })) });

/** Hands a job its answer. The question goes at once: the next look brings it
 * back if it is still waited for. */
export async function replyToJob(
  answer: QuestionnaireAnswer,
  setState: Dispatch<SetStateAction<CompanionState>>,
): Promise<void> {
  setState((s) => ({ ...s, jobs: s.jobs.map((job) => (job.question?.id === answer.questionnaire_id ? { ...job, question: null } : job)) }));
  if (!(await sendQuestionAnswer(answer))) setState((s) => ({ ...s, error: t().butler.companion.answerLost }));
}

/** Sends a card's answer. True once it arrived; until then the card stays. */
export async function replyToCard(
  answer: QuestionnaireAnswer,
  mine: AbortSignal,
  setState: Dispatch<SetStateAction<CompanionState>>,
): Promise<boolean> {
  const ok = await sendQuestionAnswer(answer);
  if (mine.aborted) return false;
  setState((s) => s.question?.id !== answer.questionnaire_id ? s : {
    ...s, question: ok ? null : s.question, error: ok ? null : t().butler.companion.answerLost,
  });
  return ok;
}

/** One set per session, for its call loop. A stopped session still reports
 * (an abort error, a last caption); those brought the pill back after Esc,
 * where nothing cleared it (live, 2026-10-18). Only the live session may
 * touch the pill. */
export function companionSinks(
  mine: AbortController,
  setState: Dispatch<SetStateAction<CompanionState>>,
  /** Was the turn just over asked (Ctrl + Alt or typed)? Read once per turn:
   * a hands-free turn that was only room noise passes silently. */
  asked: () => boolean = () => true,
  /** A question card went up (true) or is gone (false): answered, cut off by
   * a new turn, or left behind when its turn ended (it timed out). While one
   * is up the keys don't take the turn over, so a missed "gone" left Ctrl +
   * Alt dead (A7). */
  onCard: (up: boolean) => void = () => undefined,
): CallSinks {
  const live = () => !mine.signal.aborted;
  const patch = (p: Partial<CompanionState>) => {
    if (live()) setState((s) => ({ ...s, ...p }));
  };
  const card = (up: boolean) => {
    if (live()) onCard(up);
  };
  return {
    setPhase: (p) => {
      // A new question starts from a clean pill: the last answer's caption and
      // drawing showed until the new reply arrived (live, 2026-10-19).
      if (p === 'thinking') {
        patch({ phase: 'thinking', caption: '', spec: null, media: null, question: null, heard: '', error: null });
        card(false);
      }
      if (p === 'speaking') patch({ phase: 'speaking' });
      // A turn is over: keep its answer up and wait for the next question.
      // Asked, then over with nothing heard and nothing said: say so. A card
      // it asked is over with it.
      if (p === 'listening' && live()) {
        const explicit = asked();
        setState((s) => ({
          ...s,
          phase: 'following',
          question: null,
          error: s.error ?? (explicit && !s.caption && !s.spec && !s.media
            ? (s.heard ? t().butler.companion.noReply : t().butler.companion.notCaught)
            : null),
        }));
        card(false);
      }
    },
    liveCaption: (heard, caption) => patch({ heard, caption }),
    setHeard: (heard) => patch({ heard }),
    // The first drawing stays for the whole answer. A fresh parse on every
    // caption update was a new object each time, and the card rebuilt its SVG
    // for it: the drawing restarted on every chunk and never got past its
    // first frame (live, 2026-10-18).
    // The drawing comes from the whole reply as it streams; the words show
    // only as they are said (setSpoken): the voice first, then its text
    // (owner, 2026-10-20).
    setReply: (reply) => {
      if (!live()) return;
      setState((s) => (s.spec ? s : { ...s, spec: extractPresentSpec(reply).spec ?? null }));
    },
    setSpoken: (said) => patch({ caption: stripPresentTail(said) }),
    setMedia: (media) => patch({ media }),
    setFiller: () => undefined,
    setError: (error) => patch({ error }),
    setQuestion: (question) => {
      patch({ question });
      card(question !== null);
    },
    waitForVisual: () => Promise.resolve(),
    finalizeVisual: () => Promise.resolve(),
  };
}
