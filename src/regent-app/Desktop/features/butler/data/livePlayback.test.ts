import { expect, test } from 'bun:test';
import { LivePlayback } from './livePlayback';

test('streams adjacent chunks on one audio clock and stops all buffered audio on abort', async () => {
  const times: number[] = [];
  let stopped = 0;
  const ctx = {
    currentTime: 10,
    state: 'running',
    decodeAudioData: async () => ({ duration: 0.04 }),
    createBufferSource: () => ({
      start(at: number) { times.push(at); },
      stop() { stopped++; },
      connect() {},
      disconnect() {},
    }),
  } as unknown as AudioContext;
  const cancel = new AbortController();
  const playing = { src: null };
  const player = new LivePlayback(ctx, {} as AudioNode, playing, cancel.signal);
  await player.queue('AA==');
  await player.queue('AA==');
  expect(times[0]).toBe(10);
  expect(times[1]).toBeCloseTo(10.04, 5);
  const finished = player.drain();
  cancel.abort();
  await finished;
  expect(stopped).toBe(2);
  expect(playing.src).toBeNull();
  await player.queue('AA==');
  expect(times).toHaveLength(2);
});
