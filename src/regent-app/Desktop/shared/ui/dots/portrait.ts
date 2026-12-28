// The two faces Regent can have in dots: 112 across, 105 down, one 4-bit size
// each (15 = nine sixteenths of the spacing).
import { HER } from './her';
import { HIM } from './him';

export const COLS = 112;
export const ROWS = 105;

/** All places are in dots, counted from the portrait's upper left corner. */
export interface Portrait {
  /** From the middle to beside the hair, where words may begin. */
  readonly hair: number;
  /** [eye, row, first column, last column]: where a pupil can be, 1 and 2 behind
   * his glasses, 3 and 4 in her bare eyes. */
  readonly lenses: readonly (readonly number[])[];
  /** The middle of each eye: the pupils sit there plus where they look. */
  readonly eyes: readonly [readonly [number, number], readonly [number, number]];
  /** How much bigger than his the pupils are. */
  readonly pupil: number;
  readonly mouth: {
    /** The first column, and the rows a moving mouth can reach. */
    readonly column: number;
    readonly rows: readonly [number, number];
    /** From that column on, the rows of the upper and the lower lip. */
    readonly lips: readonly (readonly [number, number])[];
  };
  /** Light dots for a dark page, and dark ones for a white page. */
  readonly light: string;
  readonly ink: string;
}

export type Who = 'him' | 'her';
export const PORTRAITS: Record<Who, Portrait> = { him: HIM, her: HER };

/** A portrait's dots: the size at each place, 0 to 15. */
export function dotSizes({ light, ink }: Portrait, dark: boolean): (i: number, j: number) => number {
  const pairs = atob(dark ? ink : light);
  return (i, j) => {
    const pair = pairs.charCodeAt((j * COLS + i) >> 1);
    return i % 2 === 0 ? pair >> 4 : pair & 15;
  };
}
