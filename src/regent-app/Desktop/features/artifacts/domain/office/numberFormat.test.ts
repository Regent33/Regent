import { expect, test } from 'bun:test';
import { shownAs } from './numberFormat';

test('numbers are written the way the cell asks', () => {
  for (const [value, code, text] of [
    [1234.5, '#,##0.00', '1,234.50'],
    [1234567, '#,##0', '1,234,567'],
    [0.256, '0.0%', '25.6%'],
    [12, '€#,##0.00', '€12.00'],
    [-3.5, '#,##0.00', '-3.50'],
    [-3.5, '#,##0.0;(#,##0.0)', '(3.5)'],
    [0, '0;-0;"none"', 'none'],
    [5, '000', '005'],
    [1.5, '0.##', '1.5'],
    [2, '0.##', '2'],
    [1234567, '0.0,,"M"', '1.2M'],
    [12345, '0.00E+00', '1.23E+04'],
    [0.1 + 0.2, 'General', '0.3'],
    [12, '[$€-407] #,##0', '€ 12'],
    [7, '0 "days"', '7 days'],
    [0.5, '#.00', '.50'],
  ] as const)
    expect([value, code, shownAs(value, code).text]).toEqual([value, code, text]);
  expect(shownAs(-2, '0.00;[Red]-0.00')).toEqual({ text: '-2.00', color: '#c00000' });
});

test('days and hours come out of the day count', () => {
  for (const [value, code, text] of [
    [46022, 'd mmm yyyy', '31 Dec 2025'],
    [46022.75, 'dd/mm/yy hh:mm', '31/12/25 18:00'],
    [46022.75, 'h:mm AM/PM', '6:00 PM'],
    [46022, 'dddd', 'Wednesday'],
    [1.5, '[h]:mm', '36:00'],
    [0.0207, 'mm:ss', '29:48'],
  ] as const)
    expect([value, code, shownAs(value, code).text]).toEqual([value, code, text]);
});

test('words and yes or no pass through', () => {
  expect(shownAs('Ferry', '0.00').text).toBe('Ferry');
  expect(shownAs('12', '"Nr. "@').text).toBe('Nr. 12');
  expect(shownAs(true, '0').text).toBe('TRUE');
});
