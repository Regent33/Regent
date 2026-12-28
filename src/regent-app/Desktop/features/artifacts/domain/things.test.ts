import { expect, test } from 'bun:test';
import type { ArtifactKind } from '@/features/artifacts/viewmodels/useArtifactsList';
import { findThings, plainTitle, things } from './things';

const file = (slug: string, name: string, kind: ArtifactKind) => ({ slug, name, rel: `${slug}/${name}`, bytes: 1, kind });
const groups = [
  { slug: 'corner-store-pitch', files: [file('corner-store-pitch', 'page-1.png', 'image'), file('corner-store-pitch', 'deck.pptx', 'other')] },
  { slug: 'image-gen', files: [file('image-gen', 'red_lighthouse.png', 'image'), file('image-gen', 'cat.webp', 'image')] },
  { slug: 'odd', files: [file('odd', 'data.xyz', 'other')] },
];

test('slides are one thing with a picture of them, and every picture is its own', () => {
  const all = things(groups);
  expect(all.map((a) => [a.title, a.kind, a.shelf, a.cover?.name])).toEqual([
    ['Corner store pitch', 'PowerPoint', 'documents', 'page-1.png'],
    ['Red lighthouse', 'Picture', 'pictures', 'red_lighthouse.png'],
    ['Cat', 'Picture', 'pictures', 'cat.webp'],
    ['Odd', undefined, undefined, undefined],
  ]);
});

test('a known file stands for its folder before an unknown one', () => {
  const [mixed] = things([{ slug: 'mix', files: [file('mix', 'a.xyz', 'other'), file('mix', 'notes.md', 'text')] }]);
  expect(mixed!.file.name).toBe('notes.md');
});

test('a search looks at names and kinds, inside one shelf or all', () => {
  const all = things(groups);
  expect(findThings(all, undefined, 'light red')).toHaveLength(1);
  expect(findThings(all, 'documents', '')).toHaveLength(1);
  expect(findThings(all, undefined, 'powerpoint corner')).toHaveLength(1);
  expect(findThings(all, 'clips', '')).toHaveLength(0);
});

test('names are read as words', () => {
  expect(plainTitle('store_budget-2026.xlsx')).toBe('Store budget 2026');
  expect(plainTitle('create/jazz-night')).toBe('Jazz night');
  expect(plainTitle('.notes')).toBe('.notes');
});
