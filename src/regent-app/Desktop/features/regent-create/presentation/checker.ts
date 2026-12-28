import type { CSSProperties } from 'react';

/** A checkerboard drawn from the text tokens, so a see-through page reads as
 * see-through in the light and the dark theme alike (a raw colour would not). */
export const checker = (cell: number): CSSProperties => {
  const dim = 'color-mix(in srgb, var(--text-tertiary) 16%, transparent)';
  return {
    backgroundImage: `conic-gradient(${dim} 25%, transparent 0 50%, ${dim} 0 75%, transparent 0)`,
    backgroundSize: `${cell * 2}px ${cell * 2}px`,
  };
};
