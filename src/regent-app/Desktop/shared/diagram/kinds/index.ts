// Every newer kind of diagram by its name, with what it needs. One place to add
// one: its fields here, its drawing in draw.ts.
import { type Read, readOr } from '../read';
import { CHARTS, COMPUTING } from './charts';
import { BIOLOGY } from './biology';
import { CODE, CODE_SPACES } from './code';
import { COMPUTER } from './computer';
import { IDEAS, SPACES } from './ideas';
import { LEARNING } from './learning';
import { MATHS } from './maths';
import { ALSO } from './names';
import { CHEMISTRY, EARTH, PHYSICS } from './science';

export const FLAT_KINDS = { ...MATHS, ...PHYSICS, ...CHEMISTRY, ...EARTH, ...CHARTS, ...COMPUTING, ...COMPUTER, ...LEARNING, ...CODE, ...BIOLOGY, ...IDEAS };
export const SPACE_KINDS = { ...SPACES, ...CODE_SPACES };
const KINDS = { ...FLAT_KINDS, ...SPACE_KINDS };
type Kinds = typeof KINDS;
export type MoreKind = keyof Kinds;
export type FlatKind = keyof typeof FLAT_KINDS;
export type SpaceKind = keyof typeof SPACE_KINDS;
export type MoreOf<K extends MoreKind> = Read<Kinds[K]>;
export type MoreSpec = { [K in MoreKind]: { type: K; title: string } & MoreOf<K> }[MoreKind];

/** One of the newer kinds, by its normalized name; `null` for any other. */
export function validateKind(type: string, o: Record<string, unknown>, title: string): MoreSpec | null {
  const kind = (Object.hasOwn(KINDS, type) ? type : Object.hasOwn(ALSO, type) ? ALSO[type] : undefined) as MoreKind | undefined;
  if (kind === undefined) return null;
  const read = readOr<object>(KINDS[kind], o);
  return read === null ? null : ({ type: kind, title, ...read } as MoreSpec);
}
export const KIND_NAMES: ReadonlySet<string> = new Set([...Object.keys(KINDS), ...Object.keys(ALSO)]);
