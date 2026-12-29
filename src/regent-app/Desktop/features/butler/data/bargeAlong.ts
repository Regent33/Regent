// Hears an interruption while it is being said. Regent used to wait until they
// had finished and then for the words, one to two seconds in which he talked on
// in a low voice (owner, 2026-12-27). Now he stops at the second word that is
// theirs, and the rest of what they say is an ordinary turn.
import type { PlaybackSink } from './callTypes';
import type { LoopState, Suspect } from './loopState';
import type { Theirs } from './theirVoice';
import { liveModel } from './speechClient';
import { callerWords, wordsSoFar } from './verifyInterruption';

/** How much of it before the first look, and between two. The window that
 * noticed it holds the first 340 ms. */
const FIRST_MS = 500;
const NEXT_MS = 300;
/** No word in this much of it: a noise, and his voice comes back. */
const NOISE_MS = 1100;

/** What people say to show that they listen. */
const LISTENING = new Set('mm mmm mhm mmhmm hm hmm uh huh yeah yep yes ok okay right sure oh ah aha wow nice cool great good'.split(' '));
/** Enough on their own. */
const STOPS = new Set('stop wait no hey hold pause quiet enough regent ruth'.split(' '));

export type Meaning = 'theirs' | 'listening' | 'nothing';

/** `nothing` as well for a single word that may still become a sentence. */
export function meaning(heard: string, spoken: { reply: string; filler: string }): Meaning {
  const words = (callerWords(heard, spoken) ?? '').toLowerCase().match(/[\p{L}\p{N}']+/gu) ?? [];
  if (words.length === 0) return 'nothing';
  // To a question of his it is an answer.
  if (words.every((word) => LISTENING.has(word))) return spoken.reply.includes('?') ? 'theirs' : 'listening';
  return words.length > 1 || words.some((word) => STOPS.has(word)) ? 'theirs' : 'nothing';
}

export interface AlongDeps {
  readonly sampleRate: number;
  readonly s: LoopState;
  readonly playback: Pick<PlaybackSink, 'duck'>;
  readonly spoken: () => { reply: string; filler: string };
  /** It is theirs: he stops, and hears them out. */
  readonly takeOver: (suspect: Suspect) => void;
  readonly words?: typeof wordsSoFar;
  /** Whether it is loud enough to be them. */
  readonly theirs?: Theirs;
}

/** Call it with every new frame of a suspect. */
export function hearAlong({ sampleRate, s, playback, spoken, takeOver, words = wordsSoFar, theirs = () => true }: AlongDeps) {
  let waiting = false;
  return (suspect: Suspect) => {
    const ms = (1000 * suspect.buf.length * (suspect.buf[0]?.length ?? 0)) / sampleRate;
    // The answer to a card is judged by the server, whole. A live model's own
    // voice can't always be told from theirs.
    if (waiting || s.asking || ms < (suspect.due ?? FIRST_MS) || liveModel()) return;
    waiting = true;
    suspect.due = ms + NEXT_MS;
    void words(suspect.buf.slice(), sampleRate)
      .then((heard) => {
        if (heard === null || s.verify !== suspect) return;
        const means = meaning(heard, spoken());
        if (means === 'theirs' && theirs(suspect.buf)) return takeOver(suspect);
        suspect.listening = means === 'listening';
        if (suspect.listening || ms >= NOISE_MS) playback.duck(false);
      })
      .catch(() => undefined) // Judged at its end, as without this.
      .finally(() => { waiting = false; });
  };
}
