// The learning timeline: what counts as learned, and under which day it goes.
import { describe, expect, test } from 'bun:test';
import { toGraph } from './memory';
import { byDay, toTimeline } from './timeline';

const at = (...date: [number, number, number, number?]): number => new Date(...date).getTime() / 1000;
const words = { today: 'Today', yesterday: 'Yesterday' };

describe('toTimeline', () => {
  const { nodes } = toGraph({
    nodes: [
      { id: 'a', kind: 'fact', content: 'The ferry leaves at nine.', created_at: 100 },
      { id: 'b', kind: 'episode', content: 'A long chat', created_at: 300 },
      { id: 'c', kind: 'user', content: 'User likes short replies.' },
    ],
  });

  test('mixes memories with the skills Regent wrote, newest first', () => {
    const skills = [
      { name: 'book-a-ferry', description: 'Book the ferry.', learned_at: 200 },
      { name: 'came-with-regent', description: 'Bundled.', learned_at: null },
      null,
    ];
    expect(toTimeline(nodes, skills)).toEqual([
      { id: 'skill:book-a-ferry', kind: 'skill', name: 'book-a-ferry', detail: 'Book the ferry.', at: 200 },
      { id: 'a', kind: 'fact', name: 'The ferry leaves at nine.', at: 100 },
    ]);
  });

  test('works with an engine that sends no dates and no skills', () => {
    expect(toTimeline(toGraph({ nodes: [{ id: 'a', content: 'x' }] }).nodes, undefined)).toEqual([]);
  });
});

test('byDay names today and yesterday, and gives a year only to another one', () => {
  const now = new Date(2026, 0, 1, 8);
  const item = (id: string, when: number) => ({ id, kind: 'fact', name: id, at: when });
  const days = byDay(
    [item('a', at(2026, 0, 1, 7)), item('b', at(2026, 0, 1)), item('c', at(2025, 11, 31, 23)), item('d', at(2025, 11, 28, 12))],
    words,
    now,
  );
  expect(days.map(({ day, items }) => [day, items.map((i) => i.id)])).toEqual([
    ['Today', ['a', 'b']],
    ['Yesterday', ['c']],
    ['Sunday, December 28, 2025', ['d']],
  ]);
});
