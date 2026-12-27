import { expect, test } from 'bun:test';
import { ok, type Result, type Failure } from '@/shared/kernel/result';
import { deaconRead } from './client';
import { forgetAfter } from './remembered';

/** An engine whose answers are let go by hand. */
function engine() {
  const waiting: ((value: unknown) => void)[] = [];
  const ask = <T,>(_method: string, _params?: Record<string, unknown>) =>
    new Promise<Result<T, Failure>>((resolve) => waiting.push((value) => resolve(ok(value as T))));
  return { ask, answer: async (value: unknown) => { waiting.shift()?.(value); await new Promise((r) => setTimeout(r, 0)); } };
}

test('a page opens with the last answer, and hears again only when something is new', async () => {
  const { ask, answer } = engine();
  const heard: unknown[] = [];
  const open = () => deaconRead('skills.list', {}, (r) => heard.push(r.ok && r.value), ask);

  open();
  expect(heard).toEqual([]);
  await answer(['a']);
  expect(heard).toEqual([['a']]);

  open();
  expect(heard).toEqual([['a'], ['a']]); // at once, before the engine said a word
  await answer(['a']);
  expect(heard).toHaveLength(2);

  open();
  await answer(['a', 'b']);
  expect(heard.at(-1)).toEqual(['a', 'b']);
});

test('a page that is closed hears nothing more, but the next one profits', async () => {
  const { ask, answer } = engine();
  const heard: unknown[] = [];
  deaconRead('cron.list', {}, () => heard.push('closed page'), ask)();
  await answer([1]);
  expect(heard).toEqual([]);
  deaconRead('cron.list', {}, (r) => heard.push(r.ok && r.value), ask);
  expect(heard).toEqual([[1]]);
});

test('after a change the old answer of that area is not shown again', async () => {
  const { ask, answer } = engine();
  const seen = (method: string) => {
    let now: unknown;
    deaconRead(method, {}, (r) => (now = r.ok && r.value), ask)();
    return now;
  };
  seen('config.get');
  await answer({ on: true });
  seen('memory.list');
  await answer(['m']);
  forgetAfter('voice.status'); // only asks
  expect(seen('config.get')).toEqual({ on: true });
  forgetAfter('voice.set'); // the same settings behind it
  expect(seen('config.get')).toBeUndefined();
  expect(seen('memory.list')).toEqual(['m']);
});
