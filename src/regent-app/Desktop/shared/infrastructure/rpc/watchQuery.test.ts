import { expect, test } from 'bun:test';
import { setTimeout as sleep } from 'node:timers/promises';
import { watchQuery } from './watchQuery';

test('a notification refetches persisted data and unsubscribe stops updates', async () => {
  let refresh = () => {};
  let unsubscribed = false;
  let stored = 'original';
  const seen: string[] = [];
  const feed = watchQuery(async () => stored, (v) => seen.push(v), (fn) => {
    refresh = fn;
    return () => { unsubscribed = true; };
  }, 60_000);
  await sleep(0);
  expect(seen).toEqual(['original']);
  stored = 'updated';
  refresh();
  await sleep(0);
  expect(seen).toEqual(['original', 'updated']);
  feed.close();
  refresh();
  await sleep(0);
  expect(unsubscribed).toBe(true);
  expect(seen).toHaveLength(2);
});

test('a change during a read discards that stale response and fetches again', async () => {
  const reads: ((value: string) => void)[] = [];
  const seen: string[] = [];
  const feed = watchQuery(() => new Promise<string>((resolve) => reads.push(resolve)),
    (v) => seen.push(v), () => () => {}, 60_000);
  try {
    feed.refresh();
    reads[0]!('stale');
    await sleep(0);
    expect(seen).toEqual([]);
    expect(reads).toHaveLength(2);
    reads[1]!('current');
    await sleep(0);
    expect(seen).toEqual(['current']);
    feed.refresh();
    feed.close();
    reads[2]!('after close');
    await sleep(0);
    expect(seen).toEqual(['current']);
  } finally { feed.close(); }
});

test('polling sees changes written by a different backend with no event', async () => {
  let stored = 0;
  const seen: number[] = [];
  let updated = () => {};
  const done = new Promise<void>((resolve) => { updated = resolve; });
  const feed = watchQuery(async () => stored, (v) => {
    seen.push(v);
    if (v === 1) updated();
  }, () => () => {}, 5);
  try {
    await sleep(0);
    stored = 1;
    await done;
    expect(seen).toContain(1);
  } finally { feed.close(); }
});

test('a slow read still publishes when a poll tick occurs while it is pending', async () => {
  let calls = 0;
  const seen: number[] = [];
  const feed = watchQuery(async () => {
    const value = ++calls;
    await sleep(30);
    return value;
  }, (v) => seen.push(v), () => () => {}, 5);
  try {
    await sleep(80);
    expect(seen.length).toBeGreaterThan(0);
  } finally { feed.close(); }
});
