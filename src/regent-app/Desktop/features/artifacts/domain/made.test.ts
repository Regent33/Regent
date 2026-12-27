import { expect, test } from 'bun:test';
import type { MadeFile } from '@/shared/kernel/transcript';
import { cardsFor } from './made';

const file = (name: string): MadeFile => ({ name, rel: `trip/${name}`, bytes: 10, kind: 'other' });
const names = (files: readonly MadeFile[]) => files.map((f) => f.name);

test('a document gets a card, the script behind it does not', () => {
  expect(names(cardsFor([file('build.py'), file('cover.png'), file('deck.pptx')], 'Your deck is ready.'))).toEqual(['deck.pptx', 'cover.png']);
});

test('code gets a card when the answer names it or there is nothing else', () => {
  expect(names(cardsFor([file('build.py'), file('deck.pptx')], 'Made with `build.py`.'))).toEqual(['deck.pptx', 'build.py']);
  expect(names(cardsFor([file('index.html'), file('odd.xyz')], 'Here is your page.'))).toEqual(['index.html', 'odd.xyz']);
});

test('a picture the answer shows is not shown twice', () => {
  expect(cardsFor([file('red cat.png'), file('draw.py')], 'Here:\n\n![A cat](C:/x/trip/red%20cat.png)')).toEqual([]);
  expect(names(cardsFor([file('cat.png')], 'Saved as cat.png.'))).toEqual(['cat.png']);
});

test('documents come first and players last', () => {
  expect(names(cardsFor([file('theme.mp3'), file('view.png'), file('lake.mp4'), file('list.docx')], ''))).toEqual(['list.docx', 'view.png', 'lake.mp4', 'theme.mp3']);
});
