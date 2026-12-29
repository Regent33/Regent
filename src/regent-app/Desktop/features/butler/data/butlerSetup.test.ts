import { afterEach, describe, expect, test } from 'bun:test';
import { addCameraTrack } from './butlerSetup';

const store = new Map<string, string>();
(globalThis as { localStorage?: unknown }).localStorage = {
  getItem: (k: string) => store.get(k) ?? null,
  setItem: (k: string, v: string) => void store.set(k, v),
  removeItem: (k: string) => void store.delete(k),
};

const asks: MediaStreamConstraints[] = [];
const fakeTrack = { kind: 'video', label: 'ACER HD User Facing', stop() {} };
function stubMedia() {
  asks.length = 0;
  (globalThis as { navigator?: unknown }).navigator = {
    mediaDevices: {
      enumerateDevices: async () => [],
      getUserMedia: async (c: MediaStreamConstraints) => {
        asks.push(c);
        return { getVideoTracks: () => [fakeTrack], getTracks: () => [fakeTrack] };
      },
    },
  };
}

afterEach(() => store.clear());

describe('addCameraTrack', () => {
  test('adds just a video track to the live stream, leaving audio alone', async () => {
    stubMedia();
    const added: unknown[] = [];
    const track = await addCameraTrack({ addTrack: (t: unknown) => void added.push(t) } as unknown as MediaStream);
    expect(track).toBe(fakeTrack as unknown as MediaStreamTrack);
    expect(asks).toHaveLength(1);
    expect(Boolean(asks[0]?.audio)).toBe(false);
    expect(Boolean(asks[0]?.video)).toBe(true);
    expect(added).toEqual([fakeTrack]);
  });

  test('a refused camera resolves undefined instead of throwing', async () => {
    stubMedia();
    (navigator.mediaDevices as { getUserMedia: unknown }).getUserMedia = async () => {
      throw new Error('NotAllowedError');
    };
    expect(await addCameraTrack({ addTrack() {} } as unknown as MediaStream)).toBeUndefined();
  });
});
