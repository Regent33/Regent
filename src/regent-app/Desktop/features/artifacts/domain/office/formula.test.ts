import { expect, test } from 'bun:test';
import { type Look, Failed, Unknown, workOut } from './formula';

const SHEET = [
  [1250, 3420.5, 'Rent'],
  [1250, 2980, 'Stock'],
  [1300, 4115.25, 'Rent'],
  [undefined, 0, 'x'],
];
const look: Look = ({ sheet, row, column, rows, columns }) =>
  (sheet === undefined || sheet === 'My sheet' ? SHEET : [[7]])
    .slice(row, row + Math.min(rows, 99))
    .map((r) => Array.from({ length: columns }, (_, i) => r[column + i]));

test('sums, shares and choices come out as in Excel', () => {
  for (const [formula, value] of [
    ['SUM(A1:A3)', 3800],
    ['A1+B1', 4670.5],
    ['A1/SUM(A$1:A$3)', 1250 / 3800],
    ['SUM(A:A)', 3800],
    ["SUM('My sheet'!A1:B1)", 4670.5],
    ['Other!A1*2', 14],
    ['-2^2', 4],
    ['2+3*4%', 2.12],
    ['(1+2)*3', 9],
    ['IF(A1>1000,"much","little")', 'much'],
    ['IF(A4=0,"none",1/A4)', 'none'],
    ['IFERROR(1/B4,"no")', 'no'],
    ['"Total: "&A1', 'Total: 1250'],
    ['AVERAGE(A1:A4)', 3800 / 3],
    ['MAX(B1:B3)-MIN(B1:B3)', 1135.25],
    ['SUMIF(C1:C4,"Rent",A1:A4)', 2550],
    ['COUNTIF(A1:A4,">1250")', 1],
    ['ROUND(2.345,2)', 2.35],
    ['COUNTA(A1:A4)', 3],
    ['VLOOKUP("Stock",C1:C4,1,FALSE)', 'Stock'],
    ['SUMPRODUCT(A1:A2,B1:B2)', 8000625],
    ['AND(A1=A2,TRUE)', true],
    ['MEDIAN(A1:A3)', 1250],
  ] as const)
    expect([formula, workOut(formula, look)]).toEqual([formula, value]);
  expect(workOut('PMT(0.04/12,36,-5000)', look)).toBeCloseTo(147.62, 2);
});

test('what Excel calls a mistake is one, and what is not known is said', () => {
  expect(() => workOut('1/B4', look)).toThrow(Failed);
  for (const formula of ['WEBSERVICE("https://example.org")', 'Table1[Euro]', 'A1:', 'SUM(A1', 'nothing', '1 2'])
    expect(() => workOut(formula, look)).toThrow(Unknown);
});
