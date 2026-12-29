// Computer science: gates, the ways data is kept, and algorithms at work. What a
// model writes is only the task; the steps are worked out in algorithms.ts.
import { namesIn, readLogic } from '../algorithms';
import { lock } from '../systems';
import { flag, list, maybe, number, oneOf, or, shape, table, text, when } from '../read';

const values = (most: number, least = 1) => list(number(-1e6, 1e6), most, least);

export const COMPUTER = {
  logic: shape({ expression: when(text(120), (t) => { const l = readLogic(t); return l !== undefined && 'gate' in l && namesIn(l).length <= 4; }), inputs: or(table(flag, 4), {}) }, { expression: ['formula', 'gates'] }),
  queue: shape({ items: list(text(18), 7), kind: oneOf('queue', 'stack') }, { items: ['values'], kind: ['order'] }),
  linked: shape({ items: list(text(14), 9), double: or(flag, false), loop: or(flag, false) }, { items: ['values', 'nodes'] }),
  hash: shape({ keys: list(text(16), 10), places: or(number(3, 9), 5) }, { keys: ['items', 'values'], places: ['size', 'buckets'] }),
  searchtree: shape({ values: values(18), find: maybe(number()) }, { values: ['items', 'nodes'] }),
  halving: shape({ values: values(16, 2), find: number() }, { values: ['items'], find: ['target'] }),
  shortest: shape({ ways: list(shape({ from: text(18), to: text(18), cost: or(number(0, 1e6), 1) }, { cost: ['value', 'weight', 'distance'] }), 22), start: text(18), end: text(18), unit: or(text(10), '') }, { ways: ['links', 'edges'], start: ['from'], end: ['to', 'goal'] }),
  growth: shape({ show: or(list(text(14), 6), ['log n', 'n', 'n log n', 'n^2', '2^n']) }, { show: ['curves', 'functions'] }),
  recursion: shape({ name: or(text(12), 'f'), n: number(1, 8), less: or(list(number(1, 4), 3), [1]), stop: or(number(0, 3), 1), join: oneOf('add', 'multiply') }, { n: ['of', 'value'] }),
  memory: shape({ stack: list(shape({ name: text(14), value: or(text(16), ''), to: or(text(18), '') }, { to: ['points', 'pointer'] }), 8), heap: or(list(shape({ name: text(18), value: or(text(44), '') }), 6), []) }, { stack: ['variables'] }),
  scheduling: shape({ tasks: list(shape({ name: text(18), time: number(0.1, 1e4), from: or(number(0, 1e4), 0) }, { time: ['takes', 'burst'], from: ['arrives', 'arrival'] }), 7), rule: oneOf('turns', 'first', 'shortest'), slice: or(number(0.1, 1e4), 2) }, { tasks: ['jobs', 'processes'], slice: ['quantum'] }),
  cache: shape({ asks: list(text(8), 14, 2), places: or(number(1, 6), 3), rule: oneOf('used', 'came') }, { asks: ['requests', 'sequence'], places: ['size', 'capacity'] }),
  trie: shape({ words: list(text(12), 10) }),
  heap: shape({ values: values(15), kind: oneOf('min', 'max') }),
  packet: shape({ data: or(text(24), 'Hello'), layers: or(list(shape({ name: text(16), adds: text(10) }, { adds: ['header'] }), 5), [{ name: 'App', adds: 'HTTP' }, { name: 'Transport', adds: 'TCP' }, { name: 'Internet', adds: 'IP' }, { name: 'Link', adds: 'MAC' }]) }, { data: ['message'] }),
  keys: when(shape({ p: or(number(2, 199), 11), q: or(number(2, 199), 13), message: or(number(0, 1e5), 9) }), (k) => lock(Math.round(k.p), Math.round(k.q), Math.round(k.message)) !== undefined),
  chain: shape({ blocks: list(text(36), 5, 2), changed: maybe(number(0, 4)), to: or(text(36), '') }),
};
