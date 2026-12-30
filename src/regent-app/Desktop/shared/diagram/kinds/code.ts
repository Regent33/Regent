// Programs and the repos they live in: what a model writes after it has read them.
import { branch, flag, list, NO, number, oneOf, or, type Reader, shape, table, text } from '../read';

/** A line of code keeps its spaces at the front. */
const line: Reader<string> = (v) => (typeof v === 'string' ? v.replace(/\t/g, '  ').slice(0, 84).trimEnd() : NO);
/** Lines as a list, or a whole text that is cut at its line ends. */
const lines = (most: number): Reader<string[]> => (v) => {
  const all = (typeof v === 'string' ? v.split(/\r?\n/) : Array.isArray(v) ? v : []).slice(0, most).map(line).filter((l): l is string => l !== NO);
  return all.length === 0 ? NO : all;
};

export const CODE = {
  code: shape({ lines: lines(26), notes: or(list(shape({ line: number(1, 26), text: text(80) }, { text: ['note', 'says'] }), 8), []), run: or(list(shape({ line: number(1, 26), values: or(table(text(18), 5), {}) }), 40), []) }, { lines: ['code', 'source'], run: ['trace', 'steps'] }),
  diff: shape({ lines: lines(28), file: or(text(50), '') }, { lines: ['diff', 'patch'] }),
  imports: shape({ files: or(list(text(26), 18), []), links: list(shape({ from: text(26), to: text(26) }), 34) }, { links: ['imports', 'edges', 'calls'], files: ['nodes', 'modules'] }),
  flame: shape({ root: branch(7, 60), unit: or(text(8), '%') }),
  activity: shape({ days: list(number(0), 371, 7), start: or(number(0, 6), 0), what: or(text(20), 'commits') }, { days: ['values', 'counts'] }),
  tests: shape({ passed: number(0, 1e6), failed: or(number(0, 1e6), 0), skipped: or(number(0, 1e6), 0), names: or(list(text(60), 5), []), seconds: or(number(0), 0) }, { names: ['failures'] }),
  pipeline: shape({ stages: list(shape({ name: text(18), jobs: list(shape({ name: text(20), state: oneOf('ok', 'failed', 'running', 'waiting'), time: or(text(10), '') }, { state: ['status'] }), 6) }, { jobs: ['steps'] }), 6) }),
};
export const CODE_SPACES = {
  codecity: shape({ folders: list(shape({ name: text(22), files: list(shape({ name: text(26), lines: number(1, 1e5), hot: or(flag, false) }, { lines: ['size', 'value'], hot: ['changed', 'mark'] }), 40) }, { files: ['items'] }), 12) }, { folders: ['groups'] }),
  meaning: shape({ words: list(shape({ word: text(18), at: (v) => (Array.isArray(v) && v.length >= 2 && v.every((n) => typeof n === 'number' && Number.isFinite(n)) ? ([v[0], v[1], v[2] ?? 0] as [number, number, number]) : NO) }, { word: ['name', 'label'], at: ['vector', 'position'] }), 24, 3), near: or(text(18), '') }, { words: ['points'], near: ['mark', 'query'] }),
};
