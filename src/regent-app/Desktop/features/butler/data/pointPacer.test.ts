// The voice first, then its words (owner, 2026-10-20): a sentence's text goes
// up a moment after its voice starts, and every turn ends with its text up.
import { describe, expect, test } from 'bun:test';
import { PointPacer, VOICE_LEAD_MS } from './pointPacer';

const sleep = (ms: number) => new Promise((r) => setTimeout(r, ms));

describe('words after the voice', () => {
  test('a sentence shows a moment after its voice starts, never before', async () => {
    const pace = new PointPacer(new AbortController().signal);
    const shown: string[] = [];
    await pace.beforeSentence('Hello there.');
    pace.wordsAfterVoice((t) => shown.push(t));
    expect(shown).toEqual([]); // the voice is first
    await sleep(VOICE_LEAD_MS + 50);
    expect(shown).toEqual(['Hello there.']);
    await pace.beforeSentence('Here is how.');
    pace.wordsAfterVoice((t) => shown.push(t));
    pace.allWords((t) => shown.push(t)); // the turn ends: all of it, now
    expect(shown.at(-1)).toBe('Hello there. Here is how.');
    await sleep(VOICE_LEAD_MS + 50);
    expect(shown).toHaveLength(2); // the pending one was folded into the end
  });

  test('a turn that played no audio still shows its reply', () => {
    const pace = new PointPacer(new AbortController().signal);
    pace.caption('Done.', () => undefined);
    const shown: string[] = [];
    pace.allWords((t) => shown.push(t));
    expect(shown).toEqual(['Done.']);
  });

  test('an interrupted turn shows nothing more', async () => {
    const stop = new AbortController();
    const pace = new PointPacer(stop.signal);
    const shown: string[] = [];
    await pace.beforeSentence('One.');
    pace.wordsAfterVoice((t) => shown.push(t));
    stop.abort();
    await sleep(VOICE_LEAD_MS + 50);
    pace.allWords((t) => shown.push(t));
    expect(shown).toEqual([]);
  });
});
