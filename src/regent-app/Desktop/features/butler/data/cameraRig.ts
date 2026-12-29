// Test helper: a call's camera controller over fake tracks, frames and storage.
import { createBlackWatch } from '../domain/frameCheck';
import { type CameraSnapshot, type CameraUi, createButlerCamera } from './butlerCamera';
import type { FrameState } from './cameraFrames';

export const store = new Map<string, string>();
/** Called by each test file: a whole-suite run shares these globals, and other
 * files put their own in place. */
export function fakeStorage(): void {
  (globalThis as { localStorage?: unknown }).localStorage = {
    getItem: (k: string) => store.get(k) ?? null,
    setItem: (k: string, v: string) => void store.set(k, v),
    removeItem: (k: string) => void store.delete(k),
  };
  (globalThis as { window?: unknown }).window = new EventTarget();
}

export type FakeTrack = EventTarget & { label: string; stop: () => void };

export function rig(startWithTrack: boolean, opts: { refuse?: boolean; wanted?: boolean; hold?: boolean; realWatch?: boolean } = {}) {
  const log: string[] = [];
  const posts: Array<[CameraUi, string]> = [];
  const views: CameraSnapshot[] = [];
  let frameState: FrameState = () => {};
  let watch: ReturnType<typeof createBlackWatch> | undefined;
  let grant: (t: FakeTrack | undefined) => void = () => {};
  const mkTrack = (label: string): FakeTrack =>
    Object.assign(new EventTarget(), { label, stop: () => void log.push(`stop ${label}`) });
  const tracks: FakeTrack[] = startWithTrack ? [mkTrack('ACER HD User Facing')] : [];
  const stream = {
    getVideoTracks: () => [...tracks],
    removeTrack: (t: unknown) => void tracks.splice(tracks.indexOf(t as never), 1),
  } as unknown as MediaStream;
  const cam = createButlerCamera(
    stream,
    (v) => views.push(v),
    {
      post: async (s, d) => void posts.push([s, d]),
      add: () =>
        opts.hold
          ? new Promise((resolve) => (grant = resolve as typeof grant))
          : (async () => {
              if (opts.refuse) return undefined;
              const t = mkTrack('ACER HD User Facing');
              tracks.push(t);
              return t as unknown as MediaStreamTrack;
            })(),
      frames: (_t, onState) => {
        frameState = onState;
        if (opts.realWatch) watch = createBlackWatch(onState);
        log.push('frames start');
        return () => void log.push('frames stop');
      },
    },
    opts.wanted,
  );
  const states = () => views.map((v) => v.state); const last = () => views.at(-1) as CameraSnapshot;
  return {
    cam, log, posts, views, states, last, tracks, grant: (t?: FakeTrack) => grant(t), mkTrack,
    blackFrames: (n: number) => { for (let i = 0; i < n; i++) watch?.accept(true); },
    frame: (s: 'on' | 'black', cause?: 'nopicture') => frameState(s, cause),
    tick: () => new Promise((r) => setTimeout(r, 0)),
  };
}
