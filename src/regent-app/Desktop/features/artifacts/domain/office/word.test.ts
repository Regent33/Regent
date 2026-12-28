import { expect, test } from 'bun:test';
import { fakeParts } from './fakeParts';
import { type Paragraph, readWord } from './word';
import { counted } from './wordLists';
import type { Table } from './wordTable';

const STYLES = `<w:styles>
  <w:docDefaults><w:rPrDefault><w:rPr><w:rFonts w:asciiTheme="minorHAnsi"/><w:sz w:val="22"/></w:rPr></w:rPrDefault></w:docDefaults>
  <w:style w:type="paragraph" w:default="1" w:styleId="Normal"><w:name w:val="Normal"/><w:pPr><w:spacing w:after="150"/></w:pPr></w:style>
  <w:style w:type="paragraph" w:styleId="H1"><w:name w:val="heading 1"/><w:basedOn w:val="Normal"/><w:rPr><w:b/><w:color w:val="0B4F4C"/><w:sz w:val="32"/></w:rPr></w:style>
  <w:style w:type="paragraph" w:styleId="Loop"><w:name w:val="Loop"/><w:basedOn w:val="Loop"/></w:style>
  <w:style w:type="table" w:styleId="Grid"><w:name w:val="Grid"/><w:tblPr><w:tblBorders><w:top w:val="single" w:sz="6" w:color="112233"/><w:insideH w:val="single" w:sz="6" w:color="445566"/></w:tblBorders></w:tblPr>
    <w:tblStylePr w:type="firstRow"><w:rPr><w:b/></w:rPr><w:tcPr><w:shd w:val="clear" w:fill="EEEEEE"/></w:tcPr></w:tblStylePr></w:style>
</w:styles>`;
const NUMBERS = `<w:numbering><w:abstractNum w:abstractNumId="0">
  <w:lvl w:ilvl="0"><w:start w:val="1"/><w:numFmt w:val="decimal"/><w:lvlText w:val="%1."/><w:pPr><w:ind w:left="720" w:hanging="360"/></w:pPr></w:lvl>
  <w:lvl w:ilvl="1"><w:start w:val="1"/><w:numFmt w:val="lowerLetter"/><w:lvlText w:val="%1%2)"/></w:lvl></w:abstractNum>
  <w:abstractNum w:abstractNumId="1"><w:lvl w:ilvl="0"><w:numFmt w:val="bullet"/><w:lvlText w:val="\uf0b7"/><w:rPr><w:rFonts w:ascii="Symbol"/></w:rPr></w:lvl></w:abstractNum>
  <w:num w:numId="1"><w:abstractNumId w:val="0"/></w:num><w:num w:numId="2"><w:abstractNumId w:val="1"/></w:num></w:numbering>`;
const read = (body: string) =>
  readWord(
    fakeParts(
      {
        'word/document.xml': `<w:document><w:body>${body}<w:sectPr><w:pgSz w:w="11900" w:h="16840"/><w:pgMar w:top="1500" w:right="750" w:bottom="1500" w:left="750"/></w:sectPr></w:body></w:document>`,
        'word/styles.xml': STYLES,
        'word/numbering.xml': NUMBERS,
        'word/theme/theme1.xml':
          '<a:theme><a:themeElements><a:fontScheme><a:minorFont><a:latin typeface="Aptos"/></a:minorFont></a:fontScheme></a:themeElements></a:theme>',
      },
      {
        '': { r1: 'officeDocument word/document.xml' },
        'word/document.xml': {
          s: 'styles styles.xml',
          n: 'numbering numbering.xml',
          t: 'theme theme/theme1.xml',
          web: 'hyperlink https://example.org/',
          bad: 'hyperlink javascript:alert(1)',
          file: 'hyperlink file:///c:/x',
          p: 'image media/pier.png',
          far: 'image https://example.org/spy.png',
        },
      },
    ),
  );
const p = (inside: string, look = '') => `<w:p>${look === '' ? '' : `<w:pPr>${look}</w:pPr>`}${inside}</w:p>`;
const r = (text: string, look = '') => `<w:r><w:rPr>${look}</w:rPr><w:t>${text}</w:t></w:r>`;
const words = (one: Paragraph) => one.pieces.map((piece) => (piece.kind === 'words' ? piece.text : `<${piece.kind}>`)).join('');

test('styles, their parents and the words themselves have their say in turn', async () => {
  const word = await read(
    p(r('Title'), '<w:pStyle w:val="H1"/>') +
      p(r('plain ') + r('red', '<w:color w:val="C0392B"/><w:u w:val="single"/>')) +
      p(r('x'), '<w:pStyle w:val="Loop"/>'),
  );
  const [title, plain] = word.sheets[0] as Paragraph[];
  expect([title!.look.level, title!.look.after, title!.run]).toEqual([
    1,
    10,
    { font: 'Aptos', size: 32 / 1.5, bold: true, color: '#0B4F4C' },
  ]);
  expect(plain!.pieces.map((piece) => piece.kind === 'words' && [piece.text, piece.look.color, piece.look.under])).toEqual([
    ['plain ', undefined, undefined],
    ['red', '#C0392B', true],
  ]);
  expect([Math.round(word.width), word.pad]).toEqual([793, [100, 50, 100, 50]]);
});

test('lists count on, go deeper and start again', async () => {
  const item = (text: string, depth = 0, id = 1) => p(r(text), `<w:numPr><w:ilvl w:val="${depth}"/><w:numId w:val="${id}"/></w:numPr>`);
  const { sheets } = await read(item('a') + item('b') + item('c', 1) + item('d', 1) + item('e') + item('f', 1) + item('dot', 0, 2));
  expect((sheets[0] as Paragraph[]).map((one) => one.mark?.text)).toEqual(['1.', '2.', '2a)', '2b)', '3.', '3a)', '•']);
  expect((sheets[0]![0] as Paragraph).look).toMatchObject({ left: 48, first: -24 });
  expect([counted(4, 'lowerRoman'), counted(28, 'upperLetter'), counted(3, 'decimalZero')]).toEqual(['iv', 'BB', '03']);
});

test('only links to the web stay links, and only pictures in the file are shown', async () => {
  const link = (id: string) => `<w:hyperlink r:id="${id}">${r(id)}</w:hyperlink>`;
  const blip = (id: string) =>
    `<w:r><w:drawing><wp:inline><wp:extent cx="952500" cy="476250"/><wp:docPr descr="The pier"/><a:blip r:embed="${id}"/></wp:inline></w:drawing></w:r>`;
  const [one] = (await read(p(link('web') + link('bad') + link('file') + blip('p') + blip('far')))).sheets[0] as Paragraph[];
  expect(one!.pieces.map((piece) => (piece.kind === 'words' ? piece.href : piece.kind === 'picture' ? piece.url : ''))).toEqual([
    'https://example.org/',
    undefined,
    undefined,
    'blob:word/media/pier.png',
    undefined,
  ]);
  expect(one!.pieces[3]).toMatchObject({ width: 100, height: 50, alt: 'The pier' });
});

test('a table joins its cells and takes the looks of its style', async () => {
  const cell = (text: string, say = '') => `<w:tc><w:tcPr>${say}</w:tcPr>${p(r(text))}</w:tc>`;
  const { sheets } =
    await read(`<w:tbl><w:tblPr><w:tblStyle w:val="Grid"/><w:tblLook w:val="0020"/></w:tblPr><w:tblGrid><w:gridCol w:w="1500"/><w:gridCol w:w="3000"/></w:tblGrid>
    <w:tr>${cell('Head', '<w:gridSpan w:val="2"/>')}</w:tr><w:tr>${cell('Down', '<w:vMerge w:val="restart"/>')}${cell('1')}</w:tr><w:tr>${cell('', '<w:vMerge/>')}${cell('2')}</w:tr></w:tbl>`);
  const table = sheets[0]![0] as Table;
  expect([table.widths, table.rows.map((row) => row.map((one) => [one.across, one.down, words(one.blocks[0] as Paragraph)]))]).toEqual([
    [100, 200],
    [
      [[2, 1, 'Head']],
      [
        [1, 2, 'Down'],
        [1, 1, '1'],
      ],
      [[1, 1, '2']],
    ],
  ]);
  expect([table.rows[0]![0]!.look.back, table.rows[0]![0]!.look.edges?.top, (table.rows[0]![0]!.blocks[0] as Paragraph).run.bold]).toEqual([
    '#EEEEEE',
    '1.0px solid #112233',
    true,
  ]);
  expect([table.rows[1]![1]!.look.edges?.top, table.rows[1]![1]!.look.back]).toEqual(['1.0px solid #445566', undefined]);
});

test('a page ends where its author ended it, and deleted words stay away', async () => {
  const { sheets } = await read(
    p(r('one')) +
      p('<w:r><w:br w:type="page"/></w:r>') +
      p(r('two') + `<w:del>${r('gone')}</w:del><w:ins>${r(' new')}</w:ins>`) +
      p(r('three'), '<w:pageBreakBefore/>'),
  );
  expect(sheets.map((sheet) => (sheet as Paragraph[]).map(words))).toEqual([['one'], ['two new'], ['three']]);
});

test('a cell that claims a billion columns gets a hundred', async () => {
  const { sheets } = await read('<w:tbl><w:tr><w:tc><w:tcPr><w:gridSpan w:val="1000000000"/></w:tcPr><w:p/></w:tc></w:tr></w:tbl>');
  expect((sheets[0]![0] as Table).rows[0]![0]!.across).toBe(100);
});

test('a file without a document is refused', async () => {
  expect(await readWord(fakeParts({})).catch(String)).toContain('no document');
});
