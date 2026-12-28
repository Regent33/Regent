import { expect, test } from 'bun:test';
import { readMotionSound } from './motionSound';

test('preview accepts only bounded, equally sized mono or stereo audio', () => {
  const data = { regent: 'sound', rate: 24000, channels: [new Float32Array([0.2, 0.1])] };
  expect(readMotionSound(data)?.channels.length).toBe(1);
  expect(readMotionSound({ ...data, channels: [...data.channels, ...data.channels] })?.channels.length).toBe(2);
  expect(readMotionSound({ ...data, channels: [...data.channels, new Float32Array(1)] })).toBeUndefined();
  expect(readMotionSound({ ...data, rate: 96000 })).toBeUndefined();
  expect(readMotionSound({ ...data, channels: ['file:///outside'] })).toBeUndefined();
  expect(readMotionSound({ ...data, channels: [new Float32Array(24000 * 121)] })).toBeUndefined();
});

test('preview drops non-finite audio and views retaining unrelated memory', () => {
  const sound = (channel: Float32Array) => readMotionSound({ regent: 'sound', rate: 16000, channels: [channel] });
  expect(sound(new Float32Array([0, NaN]))).toBeUndefined();
  expect(sound(new Float32Array(16).subarray(1))).toBeUndefined();
});
