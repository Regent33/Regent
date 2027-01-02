'use client';
// Regent's shades, drawn as one piece of black glass (geometry in shades.ts,
// the glass in GlassPixels; the float and the sweeping glare are in
// app/brand.css). `px` is the size of one pixel of the art, in CSS pixels:
// 3 on the chat box, 4 on the pill, 5 on the startup screen.
import type { CSSProperties } from 'react';
import { BLACK_GLASS, GlassPixels, useSvgId } from './GlassPixels';
import { SHADES_H, SHADES_W, shadesParts } from './shades';

const PARTS = shadesParts();

/** The glass as one outline. The glare is cut to it beside the drawing, and not
 * in it: what moves inside an SVG is drawn anew for every frame, and the page
 * around it with it. */
const outline = (px: number) =>
  `path("${PARTS.body.map(([x, y, n]) => `M${x * px} ${y * px}h${n * px}v${px}h${-n * px}z`).join('')}")`;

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
  const glass = (
    <svg
      width={w}
      height={h}
      viewBox={`0 0 ${w} ${h}`}
      shapeRendering="crispEdges"
      className="shades-glass block overflow-visible"
      style={{ '--shades-px': `${px}px` } as CSSProperties}
    >
      <GlassPixels id={`${id}b`} parts={PARTS} rows={SHADES_H} px={px} tint={BLACK_GLASS} />
    </svg>
  );
  return (
    <span aria-hidden className={`inline-block ${float ? 'shades-float' : ''} ${className}`}>
      {sweep === 'none' ? glass : (
        <span className="relative block">
          {glass}
          <span className="absolute inset-0" style={{ clipPath: outline(px) }}>
            <span
              key={String(replay)}
              className={`shades-sweep shades-sweep-${sweep} absolute`}
              style={{ left: -w / 3, width: w / 4, height: h, '--sweep-to': `${w * 1.6}px` } as CSSProperties}
            />
          </span>
        </span>
      )}
    </span>
  );
}
