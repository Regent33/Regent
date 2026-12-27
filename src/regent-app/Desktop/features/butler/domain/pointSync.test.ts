import { describe, expect, test } from 'bun:test';
import type { PointLine } from '@/features/butler/data/pointer';
import { POINT_LEAD_MS, PointQueue, leadLeft, names } from './pointSync';

const point = (target: string, label = target): PointLine => ({ x: 1, y: 1, label, target });

describe('marks in step with the voice', () => {
  test('a sentence names a point by its words, never by a lone letter', () => {
    // Its key word is a loose match; the whole phrase was never said.
    expect(names('This long side is the hypotenuse.', point('the hypotenuse c', 'c'))).toBe(false);
    expect(names('This long side is the hypotenuse.', point('the hypotenuse c', 'c'), true)).toBe(true);
    expect(names('Click File, then Page setup.', point('File'))).toBe(true);
    expect(names('And this one is side a.', point('side a', 'a'))).toBe(true);
    // "a" alone is the article, not side a.
    expect(names('It is a right triangle.', point('side a', 'a'))).toBe(false);
    expect(names('Profiles are elsewhere.', point('File'))).toBe(false);
  });

  test('each mark shows with the sentence that names it', () => {
    const q = new PointQueue();
    const [c, a] = [point('hypotenuse c', 'c'), point('side a', 'a')];
    q.add(c);
    q.add(a);
    expect(q.onSentence('There are three sides.')).toBe(c); // nothing named yet: point anyway
    expect(q.onSentence('Each has a name.')).toBeNull(); // something is up; wait for a name
    expect(q.onSentence('And this one is side a.')).toBe(a);
    expect(q.drain()).toEqual([]);
  });

  test('marks never named still show, in order, after the reply', () => {
    const q = new PointQueue();
    const [b, c] = [point('side b', 'b'), point('side c', 'c')];
    q.add(b);
    q.add(c);
    expect(q.onSentence('Side c is the longest.')).toBe(c);
    expect(q.drain()).toEqual([b]);
  });

  test('the first point shows on arrival; later ones wait for their words', () => {
    const q = new PointQueue();
    const [layout, orientation] = [point('Layout tab', 'Layout'), point('Orientation')];
    expect(q.arrive(layout)).toBe(layout);
    expect(q.arrive(orientation)).toBeNull();
    expect(q.onSentence('Then pick Orientation.')).toBe(orientation);
  });

  test('the next step of a walkthrough shows at once: they clicked the last one', () => {
    const q = new PointQueue();
    const [file, menu, exporting] = [
      { ...point('File'), wait: true },
      { ...point('the first item'), wait: true },
      point('Export'),
    ];
    expect(q.arrive(file)).toBe(file);
    expect(q.arrive(menu)).toBe(menu);
    expect(q.arrive(exporting)).toBe(exporting);
    expect(q.arrive(point('Save'))).toBeNull();
  });

  test('the voice starts once the mark has had time to land', () => {
    expect(leadLeft(null, 5_000)).toBe(0);
    expect(leadLeft(1_000, 1_300)).toBe(POINT_LEAD_MS - 300);
    expect(leadLeft(1_000, 9_000)).toBe(0);
  });
});
