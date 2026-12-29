import { expect, test } from 'bun:test';
import { answerTimer } from './responseTime';
import { answerTargetMs, answerBand } from '../domain/answerWindow';

const ctx = { currentTime: 10, baseLatency: 0.01, outputLatency: 0.02 } as AudioContext;
const frame = (n: number, v = 0) => new Float32Array(n).fill(v);
const audio = (data: Float32Array) => ({ getChannelData: () => data, sampleRate: 16000 }) as unknown as AudioBuffer;

test('measure once from the last voice frame through leading silence and scheduled playback', () => {
  const times: number[] = [];
  const mark = answerTimer([frame(2048, .1),frame(8000)], 16000, 1000, ms => times.push(ms));
  mark(audio(frame(1600)),ctx,10,1500);
  expect(times).toEqual([]);
  mark(audio(new Float32Array([...frame(1120),.03])),ctx,10.1,1500);
  mark(audio(frame(64,.2)),ctx,10.2,1800);
  expect(times).toEqual([1200]);
  expect(answerBand(times[0])).toBe('late');
});

test('unvoiced input cannot generate a misleading timing', () => {
  let reported = false;
  answerTimer([frame(4096)], 48000, 500, () => { reported = true; })(audio(frame(64,.1)),ctx,10,800);
  expect(reported).toBe(false);
});

test('only a start above 350 ms misses the voice limit and earlier audio never waits', () => {
  expect(answerTargetMs).toEqual({ preferred: 200, limit: 350 });
  expect([0, 199, 200, 201, 349, 350, 351].map(answerBand))
    .toEqual(['fast', 'fast', 'fast', 'in range', 'in range', 'in range', 'late']);
});
