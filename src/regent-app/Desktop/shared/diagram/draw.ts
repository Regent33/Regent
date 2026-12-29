// One door for every kind of diagram: a checked spec goes in. The flat ones
// come out as an SVG in dots, the ones in space as a scene that can be turned.
import { classes } from './print/classes';
import { bars, funnel, heatmap, waffle } from './print/charts';
import { compare, grid, mindmap, quadrant } from './print/boards';
import { figure } from './print/figure';
import { atom, orbitals, periodic } from './print/atoms';
import { array, bits, files, git, neural, sorting, system, tables } from './print/computing';
import { circuit, field } from './print/electric';
import { formulaSheet } from './print/formula';
import { agent, decisiontree, gridworld, retrieval } from './print/agents';
import { BIOLOGY_DRAWN } from './print/biology';
import { cellular, editdistance, huffman, traversal } from './print/classics';
import { boundary, clusters, confusion, descent, fit, neighbors, roc, training } from './print/learning';
import { attention, convolution, diffusion, neuron, nextword, tokens, transformer } from './print/minds';
import { cache, chain, heap, keys, packet, scheduling, trie } from './print/systems';
import { activity, code, diff, flame, imports, pipeline, tests } from './print/program';
import { codecity, meaning } from './space/city';
import { breakdown } from './print/breakdown';
import { board, checklist, fishbone, stairs, swimlane, swot } from './print/ideas';
import { cladogram, moon, population, pulse } from './print/life';
import { areas, candles, grouped, ranges, ranking, slope, stacked, waterfall } from './print/many';
import { energy, particles, ph, reaction } from './print/matter';
import { logic } from './print/logic';
import { hash, linked, memory, queue } from './print/structures';
import { growth, halvingSheet, recursion, searchtree, shortest } from './print/algorithms';
import { forces, lever, pendulum, spring, thrown } from './print/mechanics';
import { bridge, gears, onion, story } from './print/pictures';
import { integral, plot } from './print/plots';
import { chances, matrix, placevalue, polygon, times, unitcircle, vectors } from './print/school';
import { bubble, calendar, dayring, relations, sunburst, treemap } from './print/shares';
import { bell, boxplot, histogram, scatter } from './print/statistics';
import { lens, refraction, spectrum, wave } from './print/waves';
import { type FlatKind, type MoreKind, type MoreOf, type SpaceKind } from './kinds';
import { cutaway, lattice, network3d, vectors3d } from './space/more';
import { flow } from './print/flow';
import { iceberg, pyramid, stack } from './print/layers';
import { fraction, numberLine, steps } from './print/maths';
import { radar, venn } from './print/overlap';
import type { Print, Sheet } from './print/press';
import { cycle, gauge, pie } from './print/round';
import { sequence } from './print/talk';
import { concept, tree } from './print/ties';
import { journey, plan, timeline } from './print/time';
import { balance, streams } from './print/weigh';
import type { PresentSpec } from './presentSpec';
import type { InSpace } from './inSpace';
import { bars3d, scatter3d } from './space/charts';
import { globe } from './space/globe';
import { body, model } from './space/model';
import type { Scene } from './space/scene';
import { helix, molecule, orbits } from './space/science';
import { surface } from './space/surface';

export type FlatSpec = Exclude<PresentSpec, InSpace>;

/** The newer kinds: one drawing for each, told by its fields in kinds/. */
const DRAWN: { readonly [K in FlatKind]: (s: MoreOf<K>) => Sheet } = {
  formula: formulaSheet, breakdown, matrix, plot, integral, unitcircle, vectors, placevalue, times, polygon, chances, bell, boxplot, histogram, scatter,
  forces, wave, circuit, lens, refraction, pendulum, throw: thrown, spring, field, lever, spectrum,
  atom, orbitals, periodic, reaction, ph, energy, particles, population, cladogram, moon, pulse,
  stacked, grouped, areas, bubble, treemap, sunburst, slope, waterfall, candles, ranking, calendar, relations, dayring, ranges,
  tables, system, git, array, bits, neural, sorting, files, logic, queue, linked, hash, searchtree, halving: halvingSheet, shortest, growth, recursion, memory, scheduling, cache, trie, heap, packet, keys, chain,
  descent, clusters, neighbors, boundary, confusion, roc, training, fit, neuron, attention, transformer, tokens, nextword, convolution, diffusion, decisiontree, agent, retrieval, gridworld, traversal, huffman, editdistance, cellular,
  code, diff, imports, flame, activity, tests, pipeline, ...BIOLOGY_DRAWN, swimlane, fishbone, board, swot, stairs, onion, gears, bridge, story, checklist,
};
const MODELLED: { readonly [K in SpaceKind]: (s: MoreOf<K>) => Scene } = { lattice, cutaway, vectors3d, network3d, codecity, meaning };
/** The drawing of one of the newer kinds; `undefined` for the others. */
const made = <T>(by: Partial<Record<MoreKind, unknown>>, s: { type: string }): T | undefined => (Object.hasOwn(by, s.type) ? (by[s.type as MoreKind] as (s: unknown) => T)(s) : undefined);

/** `room`: about how many px it will stand on, for those that can run across or
 * down. `k` enlarges the words of a figure that is shown small. */
export function sheetOf(s: FlatSpec, room = 1100, k = 1): Sheet {
  const newer = made<Sheet>(DRAWN, s);
  if (newer !== undefined) return newer;
  switch (s.type) {
    case 'flow': return flow(s.nodes, s.edges, { room });
    case 'state': return flow(s.states, s.transitions, { finals: s.finals, begin: true, room });
    case 'concept': return concept(s.nodes, s.edges);
    case 'class': return classes(s.classes, s.links);
    case 'tree': return tree(s.root);
    case 'cycle': return cycle(s.nodes.map((n) => n.label));
    case 'pie': return pie(s.slices);
    case 'gauge': return gauge(s);
    case 'venn': return venn(s);
    case 'radar': return radar(s);
    case 'timeline': return timeline(s.steps);
    case 'journey': return journey(s.sections);
    case 'bar': return bars(s.bars, s);
    case 'sequence': return sequence(s.messages);
    case 'plan': return plan(s);
    case 'compare': return compare(s.items);
    case 'mindmap': return mindmap(s.title, s.branches);
    case 'quadrant': return quadrant(s);
    case 'funnel': return funnel(s.steps);
    case 'waffle': return waffle(s);
    case 'heatmap': return heatmap(s);
    case 'grid': return grid(s);
    case 'layers': return stack(s.layers);
    case 'pyramid': return pyramid(s.layers);
    case 'iceberg': return iceberg(s);
    case 'balance': return balance(s);
    case 'streams': return streams(s.flows, s.unit);
    case 'fraction': return fraction(s);
    case 'numberline': return numberLine(s);
    case 'steps': return steps(s.steps);
    case 'figure': return figure(s, k);
    default: throw new Error(`no drawing for ${s.type}`);
  }
}
export const printOf = (s: FlatSpec, room?: number, k?: number): Print => sheetOf(s, room, k).print();

export function sceneOf(s: InSpace): Scene {
  const newer = made<Scene>(MODELLED, s);
  if (newer !== undefined) return newer;
  switch (s.type) {
    case 'globe': return globe(s);
    case 'solid': return body(s);
    case 'model': return model(s.parts);
    case 'surface': return surface(s);
    case 'bars3d': return bars3d(s);
    case 'scatter3d': return scatter3d(s);
    case 'molecule3d': return molecule(s);
    case 'orbits': return orbits(s);
    case 'helix': return helix(s);
    default: throw new Error(`no model for ${s.type}`);
  }
}
