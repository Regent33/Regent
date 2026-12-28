import { expect, test } from 'bun:test';
import { colorIn, relight, themeOf, tinted } from './color';
import { at, deep, every, isOn, parseXml } from './xml';

test('XML of Office files is read without their prefixes', () => {
  const root = parseXml(
    '<?xml version="1.0"?><!-- a > b --><w:p xmlns:w="x" w:val="a &gt; b" r:id="rId1" id="7"><w:r><w:t>Tom &amp; Ann &#233;&#x1F600;</w:t></w:r><w:r/><![CDATA[<raw>]]></w:p>',
  );
  const p = at(root, 'p')!;
  expect(p.attrs).toEqual({ val: 'a > b', 'r:id': 'rId1', id: '7' });
  expect(at(p, 'r/t')?.text).toBe('Tom & Ann é😀');
  expect([every(p, 'r').length, deep(root, 't').length, p.text]).toEqual([2, 1, '<raw>']);
});

test("a file's own entities are never followed, and a cut-off one gives what is there", () => {
  const bomb = '<!DOCTYPE x [<!ENTITY a "aaaa"><!ENTITY b SYSTEM "file:///c:/x">]><x>&a;&b;</x>';
  expect(JSON.stringify(parseXml(bomb))).not.toContain('aaaa,');
  expect(deep(parseXml(bomb), 'x')[0]?.text).toBe('&a;&b;');
  expect(deep(parseXml('<a><b>one</b><b>tw'), 'b').length).toBe(2);
  expect(() => parseXml('<a>'.repeat(100_000))).toThrow('too deep');
  for (const odd of ['', '<', '<a', '</a>', '<a b="', '<!--', '&#xFFFFFFFF;']) expect(() => parseXml(odd)).not.toThrow();
});

test('switches are on unless they say off', () => {
  const root = parseXml('<r><a/><b val="0"/><c val="false"/><d val="1"/></r>');
  expect(['a', 'b', 'c', 'd', 'e'].map((name) => isOn(at(root, `r/${name}`)))).toEqual([true, false, false, true, false]);
});

test('colours come from the theme, lighter or darker as the file asks', () => {
  const theme = themeOf(
    parseXml(
      '<a:theme><a:themeElements><a:clrScheme><a:accent1><a:srgbClr val="0B4F4C"/></a:accent1><a:dk1><a:sysClr val="windowText" lastClr="000000"/></a:dk1></a:clrScheme></a:themeElements></a:theme>',
    ),
  );
  const color = (xml: string) => colorIn(at(parseXml(`<f>${xml}</f>`), 'f'), theme, { tx1: 'dk1' });
  expect(color('<schemeClr val="accent1"/>')).toBe('#0B4F4C');
  expect(color('<schemeClr val="tx1"><lumMod val="50000"/><lumOff val="50000"/></schemeClr>')).toBe('#808080');
  expect(color('<srgbClr val="ff0000"><alpha val="50000"/></srgbClr>')).toBe('#ff000080');
  expect(color('<srgbClr val="red;}"/>')).toBeUndefined();
  expect([tinted('FF0000', 0), tinted('000000', 0.5), relight('FF0000', () => 1)]).toEqual(['FF0000', '808080', 'FFFFFF']);
});
