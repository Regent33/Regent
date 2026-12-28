import { expect, test } from 'bun:test';
import { scaleFor, short } from './chartScale';
import { fakeParts } from './fakeParts';
import { readWorkbook } from './sheet';
import type { Sheet } from './sheetGrid';

const cell = (ref: string, inside: string, say = '') => `<c r="${ref}" ${say}>${inside}</c>`;
const CHART = `<c:chartSpace><c:chart><c:title><a:t>Rent</a:t></c:title><c:plotArea><c:barChart><c:barDir val="col"/><c:ser><c:cat><c:strRef><c:f>Budget!$A$1:$A$2</c:f></c:strRef></c:cat><c:val><c:numRef><c:f>Budget!$B$1:$B$2</c:f><c:numCache><c:ptCount val="2"/><c:pt idx="0"><c:v>0</c:v></c:pt></c:numCache></c:numRef></c:val></c:ser></c:barChart></c:plotArea></c:chart></c:chartSpace>`;
const DRAWING = `<xdr:wsDr><xdr:twoCellAnchor><xdr:from><xdr:col>1</xdr:col><xdr:row>4</xdr:row></xdr:from><xdr:to><xdr:col>2</xdr:col><xdr:row>6</xdr:row></xdr:to><xdr:graphicFrame><xdr:cNvPr descr="Rent by month"/><c:chart r:id="c"/></xdr:graphicFrame></xdr:twoCellAnchor></xdr:wsDr>`;
/** `results`: the file says that Excel is to work out its formulas. */
const book = (cells: string, { results = false, more = '' } = {}) =>
  readWorkbook(
    fakeParts(
      {
        'xl/workbook.xml': `<workbook><sheets><sheet name="Budget" r:id="a"/><sheet name="Hidden" state="hidden" r:id="b"/><sheet name="Two" r:id="b"/></sheets><calcPr ${results ? 'fullCalcOnLoad="1"' : ''}/></workbook>`,
        'xl/worksheets/one.xml': `<worksheet><sheetViews><sheetView showGridLines="0"><pane xSplit="1" ySplit="1" state="frozen"/></sheetView></sheetViews><cols><col min="2" max="2" width="20"/></cols><sheetData>${cells}</sheetData>${more}</worksheet>`,
        'xl/worksheets/two.xml': `<worksheet><sheetData><row r="1">${cell('A1', '<v>7</v>')}</row></sheetData></worksheet>`,
        'xl/sharedStrings.xml': '<sst><si><t>January</t></si><si><r><t>Feb</t></r><r><t>ruary</t></r></si></sst>',
        'xl/styles.xml': `<styleSheet><numFmts><numFmt numFmtId="164" formatCode="€#,##0.00"/></numFmts><fonts><font><sz val="11"/></font><font><b/><sz val="18"/><color rgb="FF0B4F4C"/></font></fonts><fills><fill/><fill><patternFill patternType="solid"><fgColor rgb="FFEEEEEE"/></patternFill></fill></fills><borders><border/></borders><cellXfs><xf/><xf numFmtId="164"/><xf numFmtId="14" fontId="1" fillId="1"><alignment horizontal="center"/></xf></cellXfs></styleSheet>`,
        'xl/drawings/d.xml': DRAWING,
        'xl/charts/c.xml': CHART,
      },
      {
        '': { r: 'officeDocument xl/workbook.xml' },
        'xl/workbook.xml': {
          a: 'worksheet worksheets/one.xml',
          b: 'worksheet worksheets/two.xml',
          s: 'sharedStrings sharedStrings.xml',
          y: 'styles styles.xml',
        },
        'xl/worksheets/one.xml': { d: 'drawing ../drawings/d.xml' },
        'xl/drawings/d.xml': { c: 'chart ../charts/c.xml' },
      },
    ),
  );
const ROWS = `<row r="1">${cell('A1', '<v>0</v>', 't="s"')}${cell('B1', '<v>1250</v>', 's="1"')}</row><row r="2" ht="30">${cell('A2', '<v>1</v>', 't="s"')}${cell('B2', '<v>980.5</v>', 's="1"')}</row><row r="4">${cell('A4', '<v>46022</v>', 's="2"')}${cell('B4', '<f>SUM(B1:B2)+Two!A1</f><v>0</v>', 's="1"')}${cell('C4', '<f>NOW2(1)</f><v>5</v>')}</row>`;
const shown = (sheet: Sheet) => sheet.rows.map((row) => row.cells.map((one) => one.text));

test('cells are written as Excel writes them, and hidden sheets stay hidden', async () => {
  const workbook = await book(ROWS);
  expect(workbook.names).toEqual(['Budget', 'Two']);
  const sheet = await workbook.sheet(0);
  expect(shown(sheet)).toEqual([['January', '€1,250.00'], ['February', '€980.50'], [], ['31/12/2025', '€0.00', '5']]);
  expect([sheet.widths.map(Math.round), sheet.rows[1]!.height, sheet.frozen, sheet.lines]).toEqual([
    [64, 145, 64],
    40,
    { rows: 1, columns: 1 },
    false,
  ]);
  expect(workbook.looks[2]!.css).toMatchObject({
    fontWeight: 700,
    fontSize: '24px',
    color: '#0B4F4C',
    backgroundColor: '#EEEEEE',
    textAlign: 'center',
  });
});

test('a file that leaves the results to Excel gets them here, over sheets too, and says what it cannot', async () => {
  const sheet = await (await book(ROWS, { results: true })).sheet(0);
  expect(shown(sheet)[3]).toEqual(['31/12/2025', '€2,237.50', '=NOW2(1)']);
  expect(sheet.rows[3]!.cells.map((one) => one.open === true)).toEqual([false, false, true]);
  const round = await (
    await book(`<row r="1">${cell('A1', '<f>B1+1</f>')}${cell('B1', '<f>A1+1</f>')}${cell('C1', '<f>1/0</f>')}</row>`, { results: true })
  ).sheet(0);
  expect(round.rows[0]!.cells[2]!.text).toBe('#DIV/0!');
});

test('joined cells and charts are where the file puts them, with the numbers of the sheet', async () => {
  const sheet = await (await book(ROWS, { more: '<mergeCells><mergeCell ref="A1:C2"/></mergeCells>' })).sheet(0);
  expect([...sheet.merged]).toEqual([['0,0', { down: 2, across: 3 }]]);
  const [chart] = sheet.floating;
  expect([chart!.row, chart!.column, Math.round(chart!.width), chart!.height, chart!.alt]).toEqual([4, 1, 145, 40, 'Rent by month']);
  expect(chart!.chart).toMatchObject({
    kind: 'column',
    title: 'Rent',
    labels: ['January', 'February'],
    series: [{ values: [1250, 980.5] }],
  });
});

test('an axis has round steps', () => {
  expect(scaleFor([42, 78]).steps).toEqual([0, 20, 40, 60, 80]);
  expect(scaleFor([-5, 12]).low).toBeLessThan(0);
  expect(scaleFor([]).steps.length).toBeGreaterThan(1);
  expect([short(1250), short(3_200_000)]).toEqual(['1,250', '3.2M']);
});

test('a file made to hold the window up is cut short instead', async () => {
  const started = performance.now();
  const far = await (await book(`${ROWS}<row r="999999999">${cell('A999999999', '<v>1</v>')}</row>`)).sheet(0);
  expect([far.rows.length, far.cut]).toEqual([4, true]);
  // Every row sums all rows: 20,000 times 20,000 cells.
  const rows = Array.from(
    { length: 20_000 },
    (_, i) => `<row r="${i + 1}">${cell(`A${i + 1}`, '<v>1</v>')}${cell(`B${i + 1}`, '<f>SUM(A:A)</f>')}</row>`,
  ).join('');
  const sums = await (await book(rows, { results: true })).sheet(0);
  expect([sums.rows[0]!.cells[1]!.text, sums.rows[19_999]!.cells[1]!.open]).toEqual(['20000', true]);
  const wide = await (await book(`<row r="1">${cell('A1', '<f>SUM(A2:ZZZ9999999)</f>')}</row>`, { results: true })).sheet(0);
  expect(wide.rows[0]!.cells[0]!.text).toBe('0');
  expect(performance.now() - started).toBeLessThan(8000);
});
