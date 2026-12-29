import { expect, test } from 'bun:test';
import { METHOD_NOT_FOUND, createGapTracker } from './engineGap';

test('only method-not-found is a gap, once per method, and a late watcher catches up', () => {
  const gaps = createGapTracker();
  const seen: string[][] = [];
  gaps.watch((methods) => seen.push([...methods]));
  gaps.note('model.list', 401); // a provider error is not an engine gap
  gaps.note('providers.local', undefined);
  gaps.note('providers.local', METHOD_NOT_FOUND);
  gaps.note('providers.local', METHOD_NOT_FOUND);
  expect(seen).toEqual([['providers.local']]);

  let late: readonly string[] = [];
  const stop = gaps.watch((methods) => {
    late = methods;
  });
  expect(late).toEqual(['providers.local']);
  stop();
  gaps.note('create.list', METHOD_NOT_FOUND);
  expect(late).toEqual(['providers.local']);
  expect(seen.at(-1)).toEqual(['providers.local', 'create.list']);
});
