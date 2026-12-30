import { expect, test } from 'bun:test';
import type { RefObject } from 'react';
import { attachDismiss } from './useDismiss';

function rig() {
  const heard = new Map<string, (e: never) => void>();
  const doc = {
    addEventListener: (type: string, fn: unknown) => void heard.set(type, fn as never),
    removeEventListener: (type: string) => void heard.delete(type),
  };
  const calls: string[] = [];
  const inside = { contains: (n: unknown) => n === 'in' };
  const detach = attachDismiss(
    doc as never,
    { current: inside } as unknown as RefObject<HTMLElement>,
    () => calls.push('close'),
    () => ({ focus: () => calls.push('focus') }) as unknown as HTMLElement,
  );
  const key = (k: string) =>
    heard.get('keydown')?.({ key: k, preventDefault() {}, stopPropagation() {} } as never);
  const press = (target: string) => heard.get('pointerdown')?.({ target } as never);
  return { calls, key, press, detach, heard };
}

test('Escape closes the list and returns focus to the camera button', () => {
  const r = rig();
  r.key('Escape');
  expect(r.calls).toEqual(['close', 'focus']);
});

test('a press outside closes the list but leaves focus where the owner put it (N5)', () => {
  const r = rig();
  r.press('stage');
  expect(r.calls).toEqual(['close']);
});

test('a press inside, or another key, does nothing; detach removes both listeners', () => {
  const r = rig();
  r.press('in');
  r.key('a');
  expect(r.calls).toEqual([]);
  r.detach();
  expect(r.heard.size).toBe(0);
});
