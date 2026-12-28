import { afterEach, expect, test } from 'bun:test';
import { getButlerCamera } from '@/features/butler/data/butlerCamera';
import { type CameraView, flipBeforeAttach } from './useCameraControl';

const store = new Map<string, string>();
(globalThis as { localStorage?: unknown }).localStorage = {
  getItem: (k: string) => store.get(k) ?? null,
  setItem: (k: string, v: string) => void store.set(k, v),
};
afterEach(() => store.clear());

test('the pre-attach click flips the choice once, even if React runs the updater twice (N3)', () => {
  let view: CameraView = { state: 'off', device: '', busy: false };
  // StrictMode (and rebasing) call a state updater more than once.
  const strictSet = (u: unknown) => {
    const f = u as (v: CameraView) => CameraView;
    f(view);
    view = f(view);
  };
  flipBeforeAttach(strictSet as never);
  expect(getButlerCamera()).toBe(true);
  expect(view.state).toBe('on');
});
