// One piece of pixel glass, inside an <svg>: a top-to-bottom gradient over
// the body, light on the edges facing up, a faint cool reflection on the
// edges facing down, and the art's glare. Shared by the shades and the
// agents' characters, so everything Regent draws this way catches the same
// light. `x`/`y` place it, in pixels of the art.
import { useId } from 'react';
import type { GlassParts, Run } from './shades';

/** url(#…) references want plain ids; React's own carry punctuation. */
export const useSvgId = (prefix: string) => `${prefix}${useId().replace(/[^a-zA-Z0-9]/g, '')}`;

/** Top, middle and bottom of the gradient. */
export type Tint = readonly [string, string, string];

export const BLACK_GLASS: Tint = ['#4a4d55', '#16171a', '#060607'];

/** A colour as glass: lighter where the light comes from, deeper below. */
export const tint = (color: string): Tint => [
  `color-mix(in srgb, ${color} 55%, white)`,
  color,
  `color-mix(in srgb, ${color} 55%, black)`,
];

export function GlassPixels({ id, parts, rows, px, tint: [top, mid, bottom], x = 0, y = 0 }: {
  /** Unique in the document: names the gradient. */
  id: string;
  parts: GlassParts;
  /** The art's height, for the gradient. */
  rows: number;
  px: number;
  tint: Tint;
  x?: number;
  y?: number;
}) {
  const edge = Math.max(1, px / 6);
  const rects = (list: readonly Run[], height = px, dy = 0) =>
    list.map(([rx, ry, n]) => <rect key={`${rx},${ry}`} x={rx * px} y={ry * px + dy} width={n * px} height={height} />);
  return (
    <g transform={x === 0 && y === 0 ? undefined : `translate(${x * px} ${y * px})`}>
      <linearGradient id={id} x1="0" y1="0" x2="0" y2={rows * px} gradientUnits="userSpaceOnUse">
        <stop offset="0" style={{ stopColor: top }} />
        <stop offset="0.4" style={{ stopColor: mid }} />
        <stop offset="1" style={{ stopColor: bottom }} />
      </linearGradient>
      <g fill={`url(#${id})`}>{rects(parts.body)}</g>
      {/* Light only where glass catches it: edges facing up, the glare. */}
      <g fill="#fff" opacity={0.42}>{rects(parts.top, edge)}</g>
      <g fill="#9fb6d6" opacity={0.28}>{rects(parts.bottom, edge, px - edge)}</g>
      <g fill="#f4f4f4" opacity={0.92}>{rects(parts.glare)}</g>
    </g>
  );
}
