'use client';
// Regent's shades, drawn as one piece of black glass (geometry in shades.ts,
// the glass in GlassPixels; the float and the sweeping glare are in
// app/brand.css). `px` is the size of one pixel of the art, in CSS pixels:
// 3 on the chat box, 4 on the pill, 5 on the startup screen.
import type { CSSProperties } from 'react';
import { BLACK_GLASS, GlassPixels, useSvgId } from './GlassPixels';
import { SHADES_H, SHADES_W, shadesParts } from './shades';

const PARTS = shadesParts();

/** The glare's band of light: once (as something opens), fast (while Regent
 * thinks), now and then (idle), or never. */
export type Sweep = 'once' | 'fast' | 'idle' | 'none';

export function GlassShades({
  px,
  sweep = 'idle',
  float = true,
  replay,
  className = '',
}: {
  px: number;
  sweep?: Sweep;
  float?: boolean;
  /** A new value plays a `once` sweep again. */
  replay?: string | number | boolean;
  className?: string;
}) {
  const id = useSvgId('shades');
  const w = SHADES_W * px;
  const h = SHADES_H * px;
  return (
    <span aria-hidden className={`inline-block ${float ? 'shades-float' : ''} ${className}`}>
      <svg
        width={w}
        height={h}
        viewBox={`0 0 ${w} ${h}`}
        shapeRendering="crispEdges"
        className="shades-glass block overflow-visible"
        style={{ '--shades-px': `${px}px` } as CSSProperties}
      >
        <GlassPixels id={`${id}b`} parts={PARTS} rows={SHADES_H} px={px} tint={BLACK_GLASS} />
        {sweep !== 'none' && (
          <>
            <defs>
              <linearGradient id={`${id}s`}>
                <stop offset="0" stopColor="#fff" stopOpacity="0" />
                <stop offset="0.5" stopColor="#fff" stopOpacity="0.6" />
                <stop offset="1" stopColor="#fff" stopOpacity="0" />
              </linearGradient>
              <clipPath id={`${id}c`}>
                {PARTS.body.map(([x, y, n]) => (
                  <rect key={`${x},${y}`} x={x * px} y={y * px} width={n * px} height={px} />
                ))}
              </clipPath>
            </defs>
            <g clipPath={`url(#${id}c)`}>
              <rect
                key={String(replay)}
                className={`shades-sweep shades-sweep-${sweep}`}
                x={-w / 3}
                y={0}
                width={w / 4}
                height={h}
                fill={`url(#${id}s)`}
                style={{ '--sweep-to': `${w * 1.6}px` } as CSSProperties}
              />
            </g>
          </>
        )}
      </svg>
    </span>
  );
}
