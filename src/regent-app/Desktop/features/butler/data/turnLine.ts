// One line of a streamed voice reply, as the voice server writes it. The
// fields typed `unknown` are model-shaped: each has its own check.
import type { Questionnaire } from '@/shared/kernel/questionnaire';

export interface TurnLine {
  live?: boolean;
  stream?: boolean;
  heard?: string;
  reply?: string;
  filler?: string;
  audio?: string;
  error?: string;
  noise?: { reason?: string } | string;
  question?: unknown;
  answered?: unknown;
  /** Something he would like to remember (see `callKeep`). */
  keep?: unknown;
  point?: unknown;
  media?: unknown;
  /** On a live call: a reply of Regent's own that has a diagram in it. */
  drawn?: unknown;
  /** The names of the files this turn took along (see `callFiles`). */
  files?: unknown;
  /** The words this audio speaks (sentences only, not fillers). */
  say?: string;
}

/** Checked before it reaches a card that would otherwise render `undefined`
 * rows. */
export function isQuestionnaire(value: unknown): value is Questionnaire {
  if (typeof value !== 'object' || value === null) return false;
  const candidate = value as Partial<Questionnaire>;
  return typeof candidate.id === 'string' && Array.isArray(candidate.questions);
}
