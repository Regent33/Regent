'use client';
// An agent's character: a coloured glass body standing in a square box,
// wearing a black glass face (art in characterArt.ts), or a drawing of
// someone's own in the same glass. The shapes are different sizes inside the
// box, so a row of agents reads as a cast, not a row of identical dots. `px`
// is one pixel of the art: 1 in the status bar, 2 in lists and the picker.
// `alive`: it breathes and blinks, and hops when it or its button is hovered
// (app/agents.css).
import { type CSSProperties, useMemo } from 'react';
import { useDrawing } from '@/shared/state/agentLooks';
import { BLACK_GLASS, GlassPixels, tint, useSvgId } from './GlassPixels';
import { BOX, COLORS, FACES, SHAPES, drawingLayers, faceAt, isDrawn, type Face, type Look, type Shape } from './characters';
import { type GlassParts, type Grid, glassParts } from './shades';

const keys = <T extends object>(o: T) => Object.keys(o) as Array<keyof T>;
const BODIES = Object.fromEntries(keys(SHAPES).map((s) => [s, glassParts(SHAPES[s].grid)])) as Record<Shape, GlassParts>;
const FACE_PARTS = Object.fromEntries(
  keys(FACES).map((f) => {
    const lit = new Set<string>(FACES[f].glare);
    return [f, glassParts(FACES[f].grid, (x, y) => lit.has(`${x},${y}`))];
  }),
) as Record<Face, GlassParts>;

interface Layer {
  readonly parts: GlassParts;
  readonly rows: number;
  readonly x: number;
  readonly y: number;
}

/** A shape from the art, standing centred on the box's floor. */
function built(shape: Shape, face: Face): [Layer, Layer] {
  const grid = SHAPES[shape].grid;
  const x = Math.floor((BOX - grid[0].length) / 2);
  const y = BOX - grid.length;
  const at = faceAt(shape, face);
  return [
    { parts: BODIES[shape], rows: grid.length, x, y },
    { parts: FACE_PARTS[face], rows: FACES[face].grid.length, x: x + at.x, y: y + at.y },
  ];
}

function drawn(grid: Grid): [Layer, Layer] {
  const { body, face } = drawingLayers(grid);
  return [
    { parts: glassParts(body), rows: BOX, x: 0, y: 0 },
    { parts: glassParts(face), rows: BOX, x: 0, y: 0 },
  ];
}

/** Faces with eyes blink; shades and a visor don't. */
const BLINKS = new Set<Face>(['eyes', 'wink', 'spectacles', 'monocle', 'mustache']);

/** Each look keeps its own clock, so a row of agents never breathes in step. */
const clock = (look: Look) => [...`${look.shape}${look.color}${look.face}`].reduce((h, c) => (h * 31 + c.charCodeAt(0)) % 4700, 7);

type Placed = Pick<Layer, 'parts' | 'x' | 'y'>;

/** The cells of the box the art covers; all of it for an empty drawing. */
function edges({ parts, x, y }: Placed) {
  if (parts.body.length === 0) return { left: 0, right: BOX, top: 0, bottom: BOX };
  const rows = parts.body.map(([, at]) => at);
  return {
    left: x + Math.min(...parts.body.map(([at]) => at)),
    right: x + Math.max(...parts.body.map(([at, , w]) => at + w)),
    top: y + Math.min(...rows),
    bottom: y + Math.max(...rows) + 1,
  };
}

/** How far the art is from the middle of its box, in whole pixels of the art:
 * it stands on the box's floor, so a low one looks sunken where it is alone. */
export function offCentre(layer: Placed): readonly [x: number, y: number] {
  const { left, right, top, bottom } = edges(layer);
  return [Math.trunc((left + right - BOX) / 2), Math.trunc((top + bottom - BOX) / 2)];
}

/** What app/agents.css moves the art by. It moves whole elements (a move inside
 * an SVG is a new layout every frame), so it has to know where in the box, as
 * part of it, the body stands, how tall it is, and where the eyes are. */
export function pivots(body: Placed, face: Placed, [left, top]: readonly [number, number]): Record<`--agent-${string}`, string> {
  const [b, f] = [edges(body), edges(face)];
  const part = (cells: number) => `${+((cells / BOX) * 100).toFixed(3)}%`;
  return {
    '--agent-foot': `${part((b.left + b.right) / 2 - left)} ${part(b.bottom - top)}`,
    '--agent-eyes': `${part((f.left + f.right) / 2 - left)} ${part((f.top + f.bottom) / 2 - top)}`,
    '--agent-tall': String(+((b.bottom - b.top) / BOX).toFixed(4)),
  };
}

export function AgentCharacter({ look, drawing: unsaved, px, float = false, alive = false, centred = false, className = '' }: {
  look: Look;
  /** A drawing still being made, shown in place of the look's shape. */
  drawing?: Grid;
  px: number;
  float?: boolean;
  alive?: boolean;
  /** In the middle of its box, not on its floor: for one that stands alone. */
  centred?: boolean;
  className?: string;
}) {
  const id = useSvgId('agent');
  const saved = useDrawing(look.shape);
  const drawing = unsaved ?? saved;
  // A drawing since deleted is shown as an orb until another look is picked.
  const [body, face] = useMemo(
    () => (drawing !== undefined ? drawn(drawing) : built(isDrawn(look.shape) ? 'orb' : look.shape, look.face)),
    [drawing, look.shape, look.face],
  );
  const size = BOX * px;
  const moved = centred ? offCentre(body) : ([0, 0] as const);
  const box = { viewBox: `${moved[0] * px} ${moved[1] * px} ${size} ${size}`, shapeRendering: 'crispEdges' };
  const blinks = drawing !== undefined || BLINKS.has(look.face);
  return (
    <span
      aria-hidden
      className={`inline-block shrink-0 ${float ? 'shades-float' : ''} ${alive ? 'agent-alive' : ''} ${className}`}
      style={alive ? ({ '--alive-delay': `-${clock(look)}ms`, ...pivots(body, face, moved) } as CSSProperties) : undefined}
    >
      <span className={`block ${alive ? 'agent-breathe' : ''}`}>
        <span className={`relative block ${alive ? 'agent-hop' : ''}`}>
          <svg
            {...box}
            width={size}
            height={size}
            className="agent-body shades-glass block overflow-visible"
            style={{ '--shades-px': `${Math.max(1, px / 2)}px` } as CSSProperties}
          >
            <GlassPixels id={`${id}b`} {...body} px={px} tint={tint(COLORS[look.color])} />
          </svg>
          {/* The face, over the body: alone, so that it can blink. */}
          <svg {...box} className={`absolute inset-0 size-full overflow-visible ${alive && blinks ? 'agent-face' : ''}`}>
            <GlassPixels id={`${id}f`} {...face} px={px} tint={BLACK_GLASS} />
          </svg>
        </span>
      </span>
    </span>
  );
}
