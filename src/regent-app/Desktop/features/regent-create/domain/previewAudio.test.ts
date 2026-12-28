import { expect, test } from 'bun:test';
import { planAudio } from './previewAudio';
import { parseDetail, type AudioCue } from './project';

const voice: AudioCue = { file: 'assets/voice.wav', startS: 0, fromS: 0, volume: 1, loop: false };
const sting: AudioCue = { file: 'assets/sting.wav', startS: 2, fromS: 1.5, toS: 3, volume: 2, loop: false };
const bed: AudioCue = { file: 'assets/bed.mp3', startS: 0, fromS: 0, volume: 0.4, loop: true };

test('the audio list starts at its own times', () => {
  const at = (s: number) => planAudio([voice, sting], s, true);
  expect(at(1)).toEqual([
    { file: 'assets/voice.wav', at: 1, volume: 1, muted: false },
    // Not started yet: waits at its in-point, silent.
    { file: 'assets/sting.wav', at: 1.5, volume: 1, muted: true },
  ]);
  // Half a second after its start, from its in-point; louder than 1 plays at 1.
  expect(at(2.5)[1]).toEqual({ file: 'assets/sting.wav', at: 2, volume: 1, muted: false });
  // Past its out-point it stops.
  expect(at(4)[1].muted).toBe(true);
  // A looped bed never runs out.
  expect(planAudio([bed], 300, true)[0]).toEqual({ file: 'assets/bed.mp3', at: 300, volume: 0.4, muted: false });
});

test('scrubbing mutes and play resumes in step', () => {
  const still = planAudio([voice, bed], 3, false);
  expect(still.every((p) => p.muted)).toBe(true);
  // Positions stay right while silent, so play picks up exactly there.
  expect(still.map((p) => p.at)).toEqual([3, 3]);
  expect(planAudio([voice, bed], 3, true).map((p) => p.muted)).toEqual([false, false]);
});

test('a project reads its audio list and drops bad rows', () => {
  const row = { slug: 'clip', title: 'Clip', kind: 'motion', width: 64, height: 48, version: 1 };
  const detail = parseDetail({
    ...row,
    audio: [
      { file: 'assets/voice.wav', start_s: 0.5, from_s: 1, to_s: 2, volume: 0.8, loop: false },
      { file: 'assets/bed.mp3', loop: true },
      { file: 42 },
      { file: '../escape.wav' },
    ],
  });
  expect(detail?.audio).toEqual([
    { file: 'assets/voice.wav', startS: 0.5, fromS: 1, toS: 2, volume: 0.8, loop: false },
    { file: 'assets/bed.mp3', startS: 0, fromS: 0, volume: 1, loop: true },
  ]);
  expect(parseDetail(row)?.audio).toBeUndefined();
});
