// The diagram types added for school subjects (2026-10-20): state machines
// and class diagrams for programming, bar and line charts for statistics,
// grids for Punnett squares and truth tables, and molecules for chemistry.
// The same lenient intake and strict caps as presentValidate.
import { validateFraction } from './fraction';
import { validateGrid } from './grid';
import { validateMolecule } from './molecule';
import { validateNumberLine } from './numberLine';
import { CAP, capStr, coerceEdges, coerceNodes } from './presentCoerce';
import type { PresentEdge, PresentNode, PresentSlice, PresentSpec } from './presentSpec';
import { validateSteps } from './steps';

export type PresentState = {
  type: 'state';
  title: string;
  states: PresentNode[];
  transitions: PresentEdge[];
  /** States that end the machine. */
  finals: string[];
};
export type PresentClassBox = { name: string; fields: string[]; methods: string[] };
export type PresentLink = { from: string; to: string; kind: 'inherits' | 'has' | 'uses'; label?: string };
export type PresentClass = { type: 'class'; title: string; classes: PresentClassBox[]; links: PresentLink[] };
export type PresentBar = { type: 'bar'; title: string; bars: PresentSlice[]; unit?: string; line?: boolean };

const MORE = { classes: 8, members: 6, links: 12, bars: 12, member: 60 } as const;

const strings = (v: unknown, max: number, len: number): string[] =>
  (Array.isArray(v) ? v : [])
    .map((s) => capStr(s, len))
    .filter((s): s is string => s !== null)
    .slice(0, max);

function linkKind(v: unknown): PresentLink['kind'] {
  const k = typeof v === 'string' ? v.toLowerCase() : '';
  if (['inherits', 'extends', 'is', 'isa', 'inheritance'].includes(k)) return 'inherits';
  if (['has', 'contains', 'owns', 'composition', 'aggregation'].includes(k)) return 'has';
  return 'uses';
}

function validateClass(o: Record<string, unknown>, title: string): PresentClass | null {
  const raw = Array.isArray(o.classes) ? o.classes.slice(0, MORE.classes) : [];
  const classes: PresentClassBox[] = [];
  for (const c of raw) {
    const r = (c ?? {}) as Record<string, unknown>;
    const name = capStr(typeof c === 'string' ? c : (r.name ?? r.label), 40);
    if (!name) continue;
    classes.push({
      name,
      fields: strings(r.fields ?? r.attributes, MORE.members, MORE.member),
      methods: strings(r.methods ?? r.operations, MORE.members, MORE.member),
    });
  }
  if (classes.length === 0) return null;
  const names = new Set(classes.map((c) => c.name));
  const links: PresentLink[] = [];
  for (const l of (Array.isArray(o.links ?? o.relations) ? ((o.links ?? o.relations) as unknown[]) : []).slice(0, MORE.links)) {
    const r = (l ?? {}) as Record<string, unknown>;
    const [from, to] = [capStr(r.from, 40), capStr(r.to, 40)];
    if (!from || !to || !names.has(from) || !names.has(to)) continue;
    const label = capStr(r.label, CAP.label);
    links.push({ from, to, kind: linkKind(r.kind ?? r.type), ...(label ? { label } : {}) });
  }
  return { type: 'class', title, classes, links };
}

function validateBar(o: Record<string, unknown>, title: string): PresentBar | null {
  const raw = o.bars ?? o.items ?? o.data ?? o.values;
  const bars: PresentSlice[] = [];
  for (const b of (Array.isArray(raw) ? raw : []).slice(0, MORE.bars)) {
    const r = (b ?? {}) as Record<string, unknown>;
    const name = capStr(r.label ?? r.name ?? r.x, 24);
    const value = typeof r.value === 'number' ? r.value : typeof r.y === 'number' ? r.y : Number.NaN;
    if (name && Number.isFinite(value) && Math.abs(value) <= 1e9) bars.push({ name, value });
  }
  if (bars.length === 0) return null;
  const unit = capStr(o.unit ?? o.yLabel, 30);
  return { type: 'bar', title, bars, ...(unit ? { unit } : {}), ...(o.line === true || o.style === 'line' ? { line: true } : {}) };
}

/** The newer types, by normalized name; `null` for an unknown type. */
export function validateMore(type: string, o: Record<string, unknown>, title: string): PresentSpec | null {
  switch (type) {
    case 'state':
    case 'statemachine': {
      const states = coerceNodes(o.states ?? o.nodes);
      if (!states) return null;
      const ids = new Set(states.map((s) => s.id));
      const finals = strings(o.finals ?? o.end, CAP.nodes, CAP.label).filter((f) => ids.has(f));
      return { type: 'state', title, states, transitions: coerceEdges(o.transitions ?? o.edges, ids), finals };
    }
    case 'class':
    case 'classdiagram':
    case 'uml':
      return validateClass(o, title);
    case 'bar':
    case 'barchart':
    case 'chart':
    case 'line':
    case 'linechart':
      return validateBar(type.startsWith('line') ? { ...o, line: true } : o, title);
    case 'grid':
    case 'table':
    case 'punnett':
    case 'truthtable':
      return validateGrid(o, title);
    case 'molecule':
    case 'structure':
      return validateMolecule(o, title);
    case 'fraction':
    case 'fractions':
      return validateFraction(o, title);
    case 'numberline':
      return validateNumberLine(o, title);
    case 'steps':
    case 'working':
    case 'solution':
    case 'equation':
      return validateSteps(o, title);
    default:
      return null;
  }
}
