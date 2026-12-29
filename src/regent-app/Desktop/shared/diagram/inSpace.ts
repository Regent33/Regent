// Which diagrams stand in space and can be turned. Apart from draw.ts, so that
// asking does not load every drawing.
import { type MoreSpec, SPACE_KINDS, type SpaceKind } from './kinds';
import type { SpaceSpec } from './presentSpace';
import type { PresentSpec } from './presentSpec';

export type InSpace = SpaceSpec | Extract<MoreSpec, { type: SpaceKind }>;
const FIRST: Record<SpaceSpec['type'], true> = { globe: true, solid: true, model: true, surface: true, bars3d: true, scatter3d: true, molecule3d: true, orbits: true, helix: true };
export const inSpace = (spec: PresentSpec): spec is InSpace => Object.hasOwn(FIRST, spec.type) || Object.hasOwn(SPACE_KINDS, spec.type);
