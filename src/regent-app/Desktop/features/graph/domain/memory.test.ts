// What the graph page makes of `memory.graph` (Section 7, zero I/O): readable
// titles, malformed rows left out, search order, links, and kind colours that
// can be seen on both themes.
import { describe, expect, test } from 'bun:test';
import { kindColor } from './kinds';
import { computeDegrees, countKinds, linksOf, searchNodes, titleOf, toGraph } from './memory';

const graph = toGraph({
  nodes: [
    { id: 'a', kind: 'entity', name: 'Teo Marchetti', content: 'Teo runs the ferry project.' },
    { id: 'b', kind: 'memory', name: '', content: 'The harbour map is due in May.\nAsk Teo.' },
    { id: 'c', kind: 'episode', name: 'episode:7f31', content: '## Inés asked about the ferry' },
    { id: 'd', kind: 'user', name: '', content: 'User prefers short replies.' },
    { kind: 'memory', content: 'no id' },
    null,
  ],
  edges: [
    { src: 'a', dst: 'b', relation: 'similar_to', weight: 0.4 },
    { src: 'c', dst: 'a', relation: 'similar_to', weight: 0.9 },
    { src: 'a', dst: 'd', relation: 'from_session', weight: 1 },
    { src: 'b', dst: 'a', relation: 'similar_to', weight: 0.2 },
    { src: 'a', dst: 'gone', relation: 'similar_to', weight: 1 },
  ],
});

describe('titles', () => {
  test('a memory without a name, or named after a session id, takes its first line', () => {
    expect(graph.nodes.map((n) => n.name)).toEqual([
      'Teo Marchetti',
      'The harbour map is due in May.',
      'Inés asked about the ferry',
      'Prefers short replies.',
    ]);
    expect(graph.nodes.map((n) => n.named)).toEqual([true, false, false, false]);
  });

  test('headings and list marks are dropped, text after a heading wins', () => {
    expect(titleOf('memory', '# Notes\n\n- **Backups** run on Sunday')).toBe('Backups run on Sunday');
    expect(titleOf('memory', '')).toBe('');
  });
});

describe('shape', () => {
  test('anything malformed, or linked to nothing, is left out', () => {
    expect(graph.nodes).toHaveLength(4);
    expect(graph.edges).toHaveLength(4);
    expect(toGraph(undefined)).toEqual({ nodes: [], edges: [] });
  });

  test('degrees count both ends of a link and ignore unknown ones', () => {
    const edge = (src: string, dst: string) => ({ src, dst, relation: 'r', weight: 1 });
    const degrees = computeDegrees([{ id: 'a' }, { id: 'b' }], [edge('a', 'b'), edge('x', 'a')]);
    expect([...degrees]).toEqual([['a', 2], ['b', 1]]);
  });

  test('kinds are counted, the biggest first', () => {
    const kinds = countKinds([...graph.nodes, { ...graph.nodes[1], id: 'e' }]);
    expect(kinds[0]).toEqual({ kind: 'memory', count: 2 });
  });

  test('links are grouped by relation, the strongest first, and each memory once', () => {
    const groups = linksOf('a', graph).map((g) => [g.relation, g.nodes.map((n) => n.id)]);
    expect(groups).toEqual([['from_session', ['d']], ['similar_to', ['c', 'b']]]);
  });
});

describe('search', () => {
  const ids = (query: string, kind?: string) => searchNodes(graph.nodes, query, kind).map((n) => n.id);
  test('needs every word, ignores accents and case, and puts titles first', () => {
    expect(ids('teo')).toEqual(['a', 'b']);
    expect(ids('INES ferry')).toEqual(['c']);
    expect(ids('ferry zebra')).toEqual([]);
  });
  test('stays inside the picked kind', () => {
    expect(ids('ferry', 'episode')).toEqual(['c']);
  });
});

describe('kind colours', () => {
  // The page's --surface in app/globals.css, light and dark.
  const PAGE = { light: '#f3eee7', dark: '#292723' };
  const luminance = (hex: string) =>
    [1, 3, 5]
      .map((i) => Number.parseInt(hex.slice(i, i + 2), 16) / 255)
      .map((c) => (c <= 0.03928 ? c / 12.92 : ((c + 0.055) / 1.055) ** 2.4))
      .reduce((sum, c, i) => sum + c * [0.2126, 0.7152, 0.0722][i], 0);
  const contrast = (a: string, b: string) => {
    const [hi, lo] = [luminance(a), luminance(b)].sort((x, y) => y - x);
    return (hi + 0.05) / (lo + 0.05);
  };
  test('every kind, met or not, reads at 3:1 or better on both themes', () => {
    for (const kind of ['memory', 'user', 'episode', 'entity', 'fact', 'goal', 'preference', 'project', 'quux', ''])
      for (const [theme, page] of Object.entries(PAGE))
        expect(contrast(kindColor(kind, theme === 'dark'), page)).toBeGreaterThanOrEqual(3);
  });
});
