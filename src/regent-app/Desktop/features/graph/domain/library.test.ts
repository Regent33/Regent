// What the Library page makes of `library.add`, `.check` and `.graph` (zero I/O).
import { describe, expect, test } from 'bun:test';
import { cleanFrom, indexFile, shortName, toAdded, toCost, toFindings, toOffer } from './library';
import { bySource, linksOf, searchNodes, toGraph } from './memory';

describe('adding', () => {
  test('a source it already has is named, and has no price', () => {
    expect(toOffer({ already: 'notes.pdf' })).toEqual({ already: 'notes.pdf' });
  });

  test('the price is what the engine says; a missing number is 0, never NaN', () => {
    expect(toOffer({ name: 'notes.pdf', bytes: 2048, reads: 900, writes: 5000, model: 'maker/model' })).toEqual({
      price: { name: 'notes.pdf', bytes: 2048, reads: 900, writes: 5000, model: 'maker/model' },
    });
    expect(toOffer(null)).toEqual({ price: { name: '', bytes: 0, reads: 0, writes: 0, model: '' } });
  });

  test('only real titles come back as pages', () => {
    expect(toAdded({ source: 'notes.pdf', pages: ['Tides', 4, null], read: 10, wrote: 20 }).pages).toEqual(['Tides']);
  });

  test('"Copy as path" quotes and spaces go', () => {
    expect(cleanFrom('  "C:\\Docs\\Tide tables.pdf" ')).toBe('C:\\Docs\\Tide tables.pdf');
    expect(cleanFrom('   ')).toBe('');
  });

  test('a path or address is shown by its last part', () => {
    expect(shortName('C:\\Docs\\Tide tables.pdf')).toBe('Tide tables.pdf');
    expect(shortName('https://example.com/tides/')).toBe('tides');
  });

  test('the folder opens on every system', () => {
    expect(indexFile('C:\\Users\\a\\library')).toBe('C:\\Users\\a\\library\\index.md');
    expect(indexFile('/home/a/library')).toBe('/home/a/library/index.md');
  });
});

describe('checking', () => {
  test('a finding without a page to open or words to read is left out', () => {
    const good = { kind: 'unlinked', pages: ['Tides'], text: 'No other page links to it.' };
    const findings = [good, null, 'x', { pages: [], text: 'x' }, { pages: ['Moon'] }, { pages: [4], text: 'x' }];
    expect(toFindings({ findings })).toEqual([{ pages: ['Tides'], text: 'No other page links to it.' }]);
    expect([toFindings(null), toFindings({ findings: 'x' })]).toEqual([[], []]);
  });

  test('the cost is what the engine says; a missing number is 0', () => {
    expect(toCost({ reads: 900, writes: 5000, model: 'maker/model' })).toEqual({ reads: 900, writes: 5000, model: 'maker/model' });
    expect(toCost(null)).toEqual({ reads: 0, writes: 0, model: '' });
  });
});

describe('the map', () => {
  const graph = toGraph({
    folder: '/home/a/library',
    sources: 2,
    nodes: [
      { id: 'Tides', kind: 'page', name: 'Tides', claims: [
        { claim: 'High water comes twice a day.', source: 'tides.pdf' },
        { claim: 'Ask the harbour office.', source: null },
        { claim: 'The moon sets the rhythm.', source: 'tides.pdf' },
      ] },
      { id: 'Moon', kind: 'page', name: 'Moon', claims: [{ claim: 'It is far away.', source: 'moon.md' }] },
    ],
    edges: [{ src: 'Tides', dst: 'Moon', relation: 'see_also', weight: 1 }],
  });

  test('pages keep their folder, sources and links', () => {
    expect([graph.folder, graph.sources, graph.nodes.length]).toEqual(['/home/a/library', 2, 2]);
    expect(linksOf('Tides', graph).flatMap((l) => l.nodes.map((n) => n.name))).toEqual(['Moon']);
  });

  test('lines are grouped under the source they came from', () => {
    expect(bySource(graph.nodes[0].claims ?? [])).toEqual([
      { source: 'tides.pdf', lines: ['High water comes twice a day.', 'The moon sets the rhythm.'] },
      { source: null, lines: ['Ask the harbour office.'] },
    ]);
  });

  test('search finds a page by what it says', () => {
    expect(searchNodes(graph.nodes, 'harbour').map((n) => n.id)).toEqual(['Tides']);
  });
});
