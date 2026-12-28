import { expect, test } from 'bun:test';
import { effortStore, savedSetting } from './effortStore';

test('default, interactive changes, failed writes and a stale initial load', async () => {
  let finish!: (value: string) => void;
  const writes: string[] = [];
  const store = effortStore({
    read: () => new Promise<string>((resolve) => { finish = resolve; }),
    async save(value) {
      writes.push(value);
      if (value === 'high') throw new Error('Rejected');
    },
  });
  expect(store.get().value).toBe('default');
  const start = store.refresh();
  void store.select('low');
  const end = store.select('medium');
  expect(store.get().value).toBe('medium');
  finish('high');
  await Promise.all([start, end]);
  expect(writes).toEqual(['low', 'medium']);
  expect(store.get()).toEqual({ value: 'medium', saving: false });
  await store.select('high');
  expect(store.get().value).toBe('medium');
  expect(store.get().error).toContain('Rejected');
  await store.select('default');
  expect(store.get()).toEqual({ value: 'default', saving: false });
});

test('a switch the engine leaves out of its answer is on', async () => {
  let saved: unknown;
  const store = savedSetting(true, (value) => value !== false, {
    read: async () => saved,
    save: async (value) => { saved = value; },
  });
  await store.refresh();
  expect(store.get().value).toBe(true);
  await store.select(false);
  await store.refresh();
  expect(store.get()).toEqual({ value: false, saving: false });
});
