import { expect, test } from 'bun:test';
import { readCsv } from './csv';
import { isText, sizeText, viewOf } from './views';

test('every kind of file has its own view, whatever the case of its ending', () => {
  for (const [name, kind, view] of [
    ['a.pdf', 'other', 'pdf'],
    ['A.DOCX', 'other', 'word'],
    ['budget.xlsm', 'other', 'sheet'],
    ['deck.pptx', 'other', 'slides'],
    ['clip.mov', 'other', 'video'],
    ['rain.mp3', 'other', 'sound'],
    ['notes.md', 'text', 'markdown'],
    ['index.html', 'text', 'page'],
    ['prices.csv', 'text', 'table'],
    ['long.log', 'text', 'words'],
    ['deploy.ts', 'text', 'code'],
    ['Dockerfile', 'text', 'code'],
    ['photo.webp', 'image', 'picture'],
    ['photos.zip', 'other', 'none'],
    ['letter.doc', 'other', 'none'],
    ['table.xls', 'other', 'none'],
    ['nothing', 'other', 'none'],
  ] as const)
    expect([name, viewOf(name, kind)]).toEqual([name, view]);
});

test('words can be read raw, a drawing made of words too', () => {
  expect(isText('markdown', 'a.md')).toBe(true);
  expect(isText('picture', 'sign.svg')).toBe(true);
  expect(isText('picture', 'photo.png')).toBe(false);
  expect(isText('word', 'a.docx')).toBe(false);
});

test('a table of commas keeps what stands in quotes', () => {
  expect(readCsv('Item,Town\r\n"Rope, 10 m",Oudorp\r\n"A ""good""\ncoat",').rows).toEqual([
    ['Item', 'Town'],
    ['Rope, 10 m', 'Oudorp'],
    ['A "good"\ncoat', ''],
  ]);
  expect(readCsv('a;b;c\n1,5;2;3\n').rows).toEqual([
    ['a', 'b', 'c'],
    ['1,5', '2', '3'],
  ]);
  expect(readCsv('a\tb\n\n1\t2').rows).toEqual([['a', 'b'], [''], ['1', '2']]);
  expect(readCsv('"never closed').rows).toEqual([['never closed']]);
  expect(readCsv('1\n2\n3\n4', 2)).toEqual({ rows: [['1'], ['2']], cut: true });
  expect(readCsv('').rows).toEqual([]);
});

test('sizes read as people say them', () => {
  expect([sizeText(12), sizeText(2048), sizeText(5 * 1024 * 1024)]).toEqual(['12 B', '2.0 KB', '5.0 MB']);
});
