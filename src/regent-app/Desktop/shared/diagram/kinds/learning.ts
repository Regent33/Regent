// Machine learning and AI, and the algorithms that go with them. What a model
// writes is the data and the question; learning.ts does the learning.
import { formula } from '../space/formula';
import { flag, list, maybe, number, NO, oneOf, or, type Read, type Reader, shape, text, when } from '../read';

const spot = shape({ x: number(), y: number() });
const marked = shape({ x: number(), y: number(), group: text(20) }, { group: ['label', 'class', 'type'] });
const groups = (v: readonly { group: string }[]) => new Set(v.map((p) => p.group)).size;
const grid = (most: number, low = -1e4, high = 1e4) => when(list(list(number(low, high), most, 2), most, 2), (g) => g.every((r) => r.length === g[0].length));

export interface Fork { ask: string; yes?: Fork; no?: Fork }
/** A tree of yes and no; a bare text is an answer. */
const fork = (deep: number): Reader<Fork> => (v) => {
  const o = v !== null && typeof v === 'object' ? (v as Record<string, unknown>) : {};
  const ask = text(48)(o.ask ?? o.question ?? v);
  if (ask === NO) return NO;
  const side = (x: unknown): Fork | undefined => { const got = deep > 0 && x !== undefined ? fork(deep - 1)(x) : NO; return got === NO ? undefined : got; };
  const [yes, no] = [side(o.yes), side(o.no)];
  return { ask, ...(yes && no ? { yes, no } : {}) };
};

export const LEARNING = {
  descent: shape({ y: when(or(text(80), 'x^2'), (y) => formula(y) !== undefined), start: or(number(-1e3, 1e3), 4), rate: or(number(1e-5, 100), 0.1), steps: or(number(1, 40), 12), x: or<[number, number]>((v) => (Array.isArray(v) && v.length === 2 && v.every((n) => typeof n === 'number') && v[0] < v[1] ? [v[0], v[1]] as [number, number] : NO), [-5, 5]) }, { y: ['f', 'loss'], rate: ['learningRate', 'learning_rate'] }),
  clusters: shape({ points: list(spot, 80, 3), k: or(number(1, 5), 3), names: or(list(text(20), 5), []), x: or(text(24), ''), y: or(text(24), '') }, { k: ['groups'] }),
  neighbors: shape({ points: list(marked, 60, 2), new: spot, k: or(number(1, 15), 5), x: or(text(24), ''), y: or(text(24), '') }, { new: ['point', 'query'] }),
  boundary: shape({ points: when(list(marked, 80, 4), (v) => groups(v) === 2), x: or(text(24), ''), y: or(text(24), '') }),
  confusion: shape({ tp: number(0), fp: number(0), fn: number(0), tn: number(0), yes: or(text(20), 'Yes'), no: or(text(20), 'No') }, { yes: ['positive'], no: ['negative'] }),
  roc: shape({ cases: when(list(shape({ score: number(), yes: flag }, { yes: ['label', 'positive'] }), 200, 2), (c) => c.some((x) => x.yes) && c.some((x) => !x.yes)) }),
  training: shape({ train: list(number(), 60, 3), test: list(number(), 60, 3), what: or(text(24), 'loss') }, { test: ['validation', 'val'] }),
  fit: shape({ points: list(spot, 40, 5), degrees: or(list(number(1, 12), 3), [1, 3, 9]) }),
  decisiontree: shape({ root: (v) => { const f = fork(4)(v); return f === NO || f.yes === undefined ? NO : f; }, answers: or(list(flag, 6), []) }, { root: ['tree'], answers: ['example', 'path'] }),
  neuron: shape({ inputs: list(shape({ name: or(text(16), ''), value: number(), weight: number() }), 6), bias: or(number(), 0), activation: oneOf('sigmoid', 'relu', 'tanh', 'step', 'linear') }),
  attention: shape({ words: list(text(16), 12, 2), weights: when(list(or(list(number(0, 1e3), 12), []), 12), (w) => w.some((r) => r.length > 1)), focus: maybe(number(0, 11)) }),
  transformer: shape({ words: or(list(text(12), 6), ['The', 'cat', 'sat', 'on', 'the']), next: or(text(14), 'mat'), layers: or(number(1, 200), 12) }),
  tokens: shape({ pieces: list(text(20), 40) }, { pieces: ['tokens'] }),
  nextword: shape({ prompt: or(text(80), ''), words: list(shape({ word: text(18), score: number(-100, 100) }, { score: ['p', 'chance', 'probability', 'logit', 'value'] }), 8, 2), temperature: or(number(0.01, 5), 1) }, { words: ['candidates', 'options'] }),
  convolution: shape({ image: grid(9), filter: grid(4), name: or(text(40), '') }, { image: ['input'], filter: ['kernel'] }),
  diffusion: shape({ shape: oneOf('heart', 'star', 'moon', 'house', 'tree', 'smile', 'cat', 'flower'), prompt: or(text(60), '') }),
  agent: shape({ goal: text(48), tools: list(text(18), 6), steps: or(list(text(24), 3, 3), ['Think', 'Act', 'Look']) }),
  retrieval: shape({ question: text(60), documents: list(shape({ name: text(26), score: number(0, 1) }), 7, 2), take: or(number(1, 4), 2), answer: or(text(60), '') }, { documents: ['docs', 'chunks'] }),
  gridworld: shape({ map: when(list(text(12), 9, 2), (m) => m.some((r) => r.includes('S')) && m.some((r) => r.includes('G'))) }, { map: ['rows', 'grid'] }),
  traversal: shape({ links: list(shape({ from: text(12), to: text(12) }), 22), start: text(12), kind: oneOf('breadth', 'depth') }, { links: ['edges', 'ways'], start: ['from'] }),
  huffman: shape({ text: when(text(60), (t) => new Set(t).size > 1 && new Set(t).size <= 14) }),
  editdistance: shape({ a: text(10), b: text(10) }, { a: ['from'], b: ['to'] }),
  cellular: shape({ rows: or(list(text(28), 14), ['.O....', '..O...', 'OOO...']) }, { rows: ['start', 'cells'] }),
};
export type LearningOf<K extends keyof typeof LEARNING> = Read<(typeof LEARNING)[K]>;
