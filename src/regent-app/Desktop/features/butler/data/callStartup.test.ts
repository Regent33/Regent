import { expect, test } from 'bun:test';
import { resumeCallAudio } from './butlerSetup';
import { createButlerCamera } from './butlerCamera';
import { startCameraFrames } from './cameraFrames';

test('an audio device stuck in resume cannot block typed replies or the other device', async () => {
  let resumed = false;
  const stuck = { state: 'suspended', resume: () => new Promise(() => {}) } as unknown as AudioContext;
  const other = {
    state: 'suspended',
    resume: async () => { resumed = true; },
  } as unknown as AudioContext;
  await resumeCallAudio(stuck, other, 10);
  expect(resumed).toBe(true);
});

test('a popup camera starts off, ends with the popup and never changes Butler preferences', async () => {
  const posts: string[] = [];
  let stopped = 0;
  const track = Object.assign(new EventTarget(), { label: 'fixture', stop: () => stopped++ });
  const stream = { getVideoTracks: () => [], removeTrack: () => {} } as unknown as MediaStream;
  const changes: boolean[] = [];
  const cam = createButlerCamera(stream, () => {}, {
    add: async () => track as unknown as MediaStreamTrack,
    frames: () => () => {},
    post: async (state) => void posts.push(state),
  }, false, on => changes.push(on));
  expect(posts).toEqual(['off']);
  cam.toggle();
  await new Promise(resolve => setTimeout(resolve, 0));
  expect(posts).toEqual(['off', 'on']);
  expect(changes).toEqual([true]);
  cam.dispose();
  expect(stopped).toBe(1);
  expect(posts.at(-1)).toBe('off');
});

test('first camera frame is grabbed without a 2.5 second delay', async () => {
  const old = globalThis.ImageCapture;
  const doc = globalThis.document;
  let grabs = 0;
  try {
    if (!doc) Object.assign(globalThis, {document:{createElement: () => ({})}});
    Object.assign(globalThis, {ImageCapture: class {
      grabFrame() { grabs++; return Promise.reject(new Error('test')); }
    }});
    const track = Object.assign(new EventTarget(), { label: 'fixture' }) as unknown as MediaStreamTrack;
    const stop = startCameraFrames(track, () => {});
    stop();
    expect(grabs).toBe(1);
  } finally {
    Object.assign(globalThis, { ImageCapture: old });
    if (!doc) Reflect.deleteProperty(globalThis, 'document');
  }
});
