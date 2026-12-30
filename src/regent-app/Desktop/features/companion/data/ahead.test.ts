import { expect, test } from 'bun:test';
import { workAhead } from './ahead';

/** 0.1 s frames, `loud` or not, into one recording. */
function talking(again: boolean[]) {
  const heard: number[] = [];
  const frames: Float32Array[] = [];
  const ahead = workAhead(async (so_far) => {
    heard.push(so_far.length);
    return { again: again.shift() ?? false };
  });
  const say = async (n: number, level = 0.05) => {
    for (let i = 0; i < n; i++) {
      frames.push(new Float32Array(1600).fill(level));
      ahead(frames, 16000, level);
      await Promise.resolve();
      await Promise.resolve();
    }
  };
  return { heard, say };
}

test('the words so far are sent while someone talks, until nothing can come of them', async () => {
  const { heard, say } = talking([true, true, false]);
  await say(11);
  expect(heard).toEqual([]);
  await say(40);
  expect(heard).toHaveLength(3);
  expect(heard[0]).toBeGreaterThanOrEqual(12);
  expect(heard[1]! - heard[0]!).toBeGreaterThanOrEqual(4);
});

test('silence is never sent, and a question is let go after one look', async () => {
  const { heard, say } = talking([false]);
  await say(60, 0);
  expect(heard).toEqual([]);
  await say(60);
  expect(heard).toHaveLength(1);
});

test('one at a time, and an error ends it', async () => {
  let sent = 0;
  const frames: Float32Array[] = [];
  const ahead = workAhead(() => { sent += 1; return Promise.reject(new Error('gone')); });
  for (let i = 0; i < 60; i++) {
    frames.push(new Float32Array(1600).fill(0.05));
    ahead(frames, 16000, 0.05);
    await Promise.resolve();
  }
  expect(sent).toBe(1);
});
