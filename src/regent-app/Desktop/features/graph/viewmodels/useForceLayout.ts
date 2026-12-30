'use client';
// Where every memory sits, by d3-force. d3 moves the node objects in place and
// the canvas reads them straight from here, so a tick never touches React.
// Most of the settling happens before the first picture (`settle`): the graph
// opens already in shape instead of bursting out of the middle. The simulation
// then runs down to rest by itself, and stops when the page closes.
import { useEffect, useMemo } from 'react';
import {
  forceCollide,
  forceLink,
  forceManyBody,
  forceSimulation,
  forceX,
  forceY,
  type Simulation,
  type SimulationLinkDatum,
  type SimulationNodeDatum,
} from 'd3-force';
import type { GraphEdge, MemoryGraph } from '@/features/graph/domain/memory';

export interface LayoutNode extends SimulationNodeDatum {
  readonly id: string;
  readonly kind: string;
  readonly name: string;
  readonly degree: number;
  readonly radius: number;
  x: number;
  y: number;
}

type LayoutLink = SimulationLinkDatum<LayoutNode> & { weight: number };

export interface ForceLayout {
  readonly nodes: LayoutNode[];
  readonly edges: readonly GraphEdge[];
  /** Pin a dragged node (fx/fy) and reheat this, and its neighbours follow. */
  readonly sim: Simulation<LayoutNode, LayoutLink>;
}

/** The better connected, the bigger, so the hubs read first; capped so none
 * covers its neighbours. */
export const nodeRadius = (degree: number): number => Math.min(26, 6 + 2 * degree ** 0.8);

/** How long opening the page may spend on shaping the graph, in ms. A few
 * hundred memories come to rest within it. */
const SETTLE_MS = 220;

export function createLayout(graph: MemoryGraph, still: boolean): ForceLayout {
  // x and y are set by forceSimulation before anyone reads them.
  const nodes = graph.nodes.map(
    (n) => ({ id: n.id, kind: n.kind, name: n.name, degree: n.degree, radius: nodeRadius(n.degree) }) as LayoutNode,
  );
  const links: LayoutLink[] = graph.edges.map((e) => ({ source: e.src, target: e.dst, weight: e.weight }));
  // A round graph comes from the balance: repulsion with a limited range (or
  // unlinked islands drift away for ever), a weak pull to the middle on each
  // axis (forceCenter only moves the average, it gathers no stragglers), and
  // links soft enough not to set the outline themselves.
  const sim = forceSimulation<LayoutNode>(nodes)
    .stop()
    .velocityDecay(0.3)
    .force('charge', forceManyBody<LayoutNode>().strength(-520).distanceMax(700))
    .force(
      'link',
      forceLink<LayoutNode, LayoutLink>(links)
        .id((d) => d.id)
        .distance((l) => 62 + 20 / Math.sqrt(Math.max(1, l.weight)))
        .strength((l) => Math.min(0.4, 0.18 + l.weight * 0.04)),
    )
    .force('x', forceX<LayoutNode>(0).strength(0.07))
    .force('y', forceY<LayoutNode>(0).strength(0.09))
    .force('collide', forceCollide<LayoutNode>().radius((d) => d.radius + 6));

  const until = performance.now() + SETTLE_MS;
  while (sim.alpha() > sim.alphaMin() && performance.now() < until) sim.tick();
  // Reduced motion: what is left to settle would be movement for its own sake.
  if (still) sim.alpha(0);
  return { nodes, edges: graph.edges, sim };
}

export function useForceLayout(graph: MemoryGraph, still: boolean): ForceLayout {
  const layout = useMemo(() => createLayout(graph, still), [graph, still]);
  useEffect(() => {
    if (layout.sim.alpha() > layout.sim.alphaMin()) layout.sim.restart();
    return () => void layout.sim.stop();
  }, [layout]);
  return layout;
}
