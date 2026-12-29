import { describe, expect, test } from 'bun:test';
import { createFramePump, type GrabbedFrame } from './cameraFrames';

const W = 64 * 48;
const black = (): GrabbedFrame => ({
  luma: new Uint8Array(W).fill(1),
  toBlob: async () => new Blob(['b']),
});
const bright = (): GrabbedFrame => ({
  luma: new Uint8Array(W).fill(140),
  toBlob: async () => new Blob(['ok']),
});

function pumpOver(frames: GrabbedFrame[]) {
  const posts: Blob[] = [];
  const states: string[] = [];
  const queue = [...frames];
  const pump = createFramePump({
    grab: async () => queue.shift() as GrabbedFrame,
    post: (b) => void posts.push(b),
    onState: (s) => states.push(s),
  });
  return { pump, posts, states };
}

describe('frame pump', () => {
  test('black frames are never posted; the third reports black', async () => {
    const { pump, posts, states } = pumpOver([black(), black(), black(), black()]);
    for (let i = 0; i < 4; i++) await pump.tick();
    expect(posts).toHaveLength(0);
    expect(states).toEqual(['black']);
  });

  test('a normal frame after black reports on and posting resumes', async () => {
    const { pump, posts, states } = pumpOver([black(), black(), black(), bright(), bright()]);
    for (let i = 0; i < 5; i++) await pump.tick();
    expect(states).toEqual(['black', 'on']);
    expect(posts).toHaveLength(2);
  });

  test('a grab that throws is skipped, not fatal', async () => {
    const posts: Blob[] = [];
    let n = 0;
    const pump = createFramePump({
      grab: async () => {
        if (n++ === 0) throw new Error('track not readable');
        return bright();
      },
      post: (b) => void posts.push(b),
      onState: () => {},
    });
    await pump.tick();
    await pump.tick();
    expect(posts).toHaveLength(1);
  });
});

describe('a camera that stops sending frames', () => {
  const hang = (): Promise<GrabbedFrame> => new Promise(() => {});

  test('a grab that never settles times out, so the next tick can run', async () => {
    const posts: Blob[] = [];
    let n = 0;
    const pump = createFramePump({
      grab: () => (n++ === 0 ? hang() : Promise.resolve(bright())),
      post: (b) => void posts.push(b),
      onState: () => {},
      grabTimeoutMs: 10,
    });
    await pump.tick();
    await pump.tick();
    expect(posts).toHaveLength(1);
  });

  test('three failed grabs in a row publish black with the no-picture cause', async () => {
    const states: Array<[string, string | undefined]> = [];
    const pump = createFramePump({
      grab: hang,
      post: () => {},
      onState: (s, cause) => states.push([s, cause]),
      grabTimeoutMs: 5,
    });
    for (let i = 0; i < 3; i++) await pump.tick();
    expect(states).toEqual([['black', 'nopicture']]);
  });

  test('nothing is posted after stop, even for a frame already in flight', async () => {
    const posts: Blob[] = [];
    let release: (b: Blob) => void = () => {};
    const slow: GrabbedFrame = {
      luma: new Uint8Array(W).fill(140),
      toBlob: () => new Promise<Blob>((resolve) => (release = resolve)),
    };
    const pump = createFramePump({
      grab: async () => slow,
      post: (b) => void posts.push(b),
      onState: () => {},
    });
    const ticking = pump.tick();
    await new Promise((r) => setTimeout(r, 0));
    pump.stop();
    release(new Blob(['late']));
    await ticking;
    expect(posts).toHaveLength(0);
  });
});
