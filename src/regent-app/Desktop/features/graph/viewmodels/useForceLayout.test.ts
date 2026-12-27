// The layout opens in shape (Section 7, zero I/O): dots clear of each other,
// linked memories nearer than strangers, and unlinked ones not adrift.
import { expect, test } from 'bun:test';
import { toGraph } from '@/features/graph/domain/memory';
import { createLayout } from './useForceLayout';

test('a small graph is settled when it opens', () => {
  const ids = [...'abcdefghij'];
  const graph = toGraph({
    nodes: ids.map((id) => ({ id, kind: 'memory', content: id })),
    edges: ['ab', 'ac', 'bc', 'de', 'df', 'ef'].map(([src, dst]) => ({ src, dst, relation: 'similar_to', weight: 1 })),
  });
  const { nodes } = createLayout(graph, true);
  const gap = (a: string, b: string) => {
    const [p, q] = [a, b].map((id) => nodes[ids.indexOf(id)]);
    return Math.hypot(p.x - q.x, p.y - q.y);
  };
  for (const a of nodes)
    for (const b of nodes) if (a.id < b.id) expect(gap(a.id, b.id)).toBeGreaterThan(a.radius + b.radius);
  expect(gap('a', 'b')).toBeLessThan(gap('a', 'd'));
  for (const n of nodes) expect(Math.hypot(n.x, n.y)).toBeLessThan(700);
});
