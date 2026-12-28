import { expect, test } from 'bun:test';
import { hearAlong, meaning } from './bargeAlong';
import { createLoopState, type Suspect } from './loopState';

const spoken = { reply: 'The house has a red roof and two windows.', filler: 'One moment.' };

test('their words are told from his own, and from a sign that they listen', () => {
  for (const heard of ['no, the other one', 'Stop.', 'wait', 'make it blue', 'okay but make it blue']) {
    expect(meaning(heard, spoken)).toBe('theirs');
  }
  for (const heard of ['Mm-hm.', 'yeah', 'Okay, great.', 'uh huh']) expect(meaning(heard, spoken)).toBe('listening');
  // His voice from the speakers, a noise, a word that may go on.
  for (const heard of ['a red roof and', '', 'the']) expect(meaning(heard, spoken)).toBe('nothing');
  // He asked, so it is the answer.
  expect(meaning('yeah', { ...spoken, reply: 'Shall I add a door?' })).toBe('theirs');
});

/** A suspect that grows by one 43 ms frame at a time; each look is answered. */
async function listen(words: (string | null)[], frames: number, asking = false) {
  const s = createLoopState(32);
  const suspect: Suspect = { buf: [], silence: 0 };
  s.verify = suspect;
  s.asking = asking;
  const log: string[] = [];
  const along = hearAlong({
    sampleRate: 48000, s, spoken: () => spoken,
    playback: { duck: (on) => log.push(on ? 'low' : 'back') },
    takeOver: () => { s.verify = null; log.push(`theirs at ${suspect.buf.length}`); },
    words: async () => {
      log.push('look');
      const heard = words.shift();
      return heard === undefined ? '' : heard;
    },
  });
  for (let i = 0; i < frames && s.verify; i++) {
    suspect.buf.push(new Float32Array(2048));
    along(suspect);
    for (let n = 0; n < 6; n++) await null;
  }
  return { log, suspect };
}

test('he stops while they are still talking', async () => {
  const { log } = await listen(['the', 'no the other'], 40);
  expect(log).toEqual(['look', 'look', 'theirs at 20']); // 0.9 s, not after the end
});

test('a noise gives him his voice back, and a sign of listening at once', async () => {
  const noise = await listen([], 28);
  expect(noise.log).toEqual(['look', 'look', 'look', 'back']);
  const nod = await listen(['mm-hm'], 13);
  expect(nod.log).toEqual(['look', 'back']);
  expect(nod.suspect.listening).toBe(true);
});

test('without a recognizer here, and while a card waits, the server judges as before', async () => {
  expect((await listen([null, null, null, null], 30)).log).toEqual(['look', 'look', 'look']);
  expect((await listen(['no the other'], 30, true)).log).toEqual([]);
});
