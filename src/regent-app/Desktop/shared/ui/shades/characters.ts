// The agents' characters: a coloured glass body wearing a black glass face
// (art in characterArt.ts), or one someone drew themselves, coloured the
// same way. Drawn like the shades (GlassPixels). Every agent has a look from
// its name until someone picks another, or a photo (shared/state/agentLooks). Pure.
import { COLORS, FACES, SHAPES } from './characterArt';
import type { Grid } from './shades';

export { COLORS, FACES, SHAPES };

/** The box every character is drawn in, in pixels of the art: the shapes
 * differ in size inside it, so a lantern stands taller than a gem. */
export const BOX = 14;

export type Shape = keyof typeof SHAPES;
export type Face = keyof typeof FACES;
export type Color = keyof typeof COLORS;
/** A drawing of someone's own, by its id (shared/state/agentLooks). */
export type Drawn = `drawn:${string}`;

export interface Look {
  readonly shape: Shape | Drawn;
  readonly color: Color;
  /** Unused by a drawing, which brings its own face. */
  readonly face: Face;
}

export const isDrawn = (shape: Look['shape']): shape is Drawn => shape.startsWith('drawn:');

/** Where the face goes on the body, in its cells: centred, on the eye row. */
export function faceAt(shape: Shape, face: Face): { x: number; y: number } {
  const body = SHAPES[shape];
  const f = FACES[face].grid;
  return { x: Math.floor((body.grid[0].length - f[0].length) / 2), y: body.eyes - Math.floor(f.length / 2) };
}

const keys = <T extends object>(o: T) => Object.keys(o) as Array<keyof T>;

/** The look an agent has until someone picks one: from its name (FNV-1a),
 * so it is the same everywhere, every time. */
export function defaultLook(name: string): Look {
  let h = 0x811c9dc5;
  for (const ch of name) h = Math.imul(h ^ ch.codePointAt(0)!, 0x01000193) >>> 0;
  const pick = <T>(list: readonly T[], shift: number) => list[(h >>> shift) % list.length];
  return { shape: pick(keys(SHAPES), 0), color: pick(keys(COLORS), 8), face: pick(keys(FACES), 16) };
}

const known = (o: object, k: unknown): k is string => typeof k === 'string' && Object.hasOwn(o, k);
const DRAWN_ID = /^drawn:[a-z0-9]{1,16}$/;

/** A look read back from storage: whole and known, or nothing. */
export function parseLook(raw: unknown): Look | null {
  if (typeof raw !== 'object' || raw === null) return null;
  const { shape, color, face } = raw as Record<string, unknown>;
  const shaped = known(SHAPES, shape) || (typeof shape === 'string' && DRAWN_ID.test(shape));
  return shaped && known(COLORS, color) && known(FACES, face)
    ? { shape: shape as Look['shape'], color: color as Color, face: face as Face }
    : null;
}

/** A photo in place of a character, already cut to a square by the engine. */
export interface Photo {
  readonly photo: string;
}
export type Picture = Look | Photo;

export const isPhoto = (picture: Picture): picture is Photo => 'photo' in picture;

const PHOTO = /^data:image\/(?:png|jpeg);base64,[A-Za-z0-9+/]+=*$/;

/** A picture the engine kept, and the drawing it wears, or nothing. */
export function parsePicture(raw: unknown): { picture: Picture; drawing?: Grid } | null {
  const { photo, drawing } = Object(raw) as Record<string, unknown>;
  if (typeof photo === 'string') return PHOTO.test(photo) ? { picture: { photo } } : null;
  const picture = parseLook(raw);
  const grid = parseDrawing(drawing);
  return picture === null ? null : { picture, ...(grid === null ? {} : { drawing: grid }) };
}

/** A drawing: BOX rows of BOX cells, `#` body, `f` face, `.` empty. */
export const BLANK: Grid = Array.from({ length: BOX }, () => '.'.repeat(BOX));
const CELLS = new RegExp(`^[.#f]{${BOX}}$`);

/** A drawing read back from storage: the right size, known cells, not empty. */
export function parseDrawing(raw: unknown): Grid | null {
  if (!Array.isArray(raw) || raw.length !== BOX) return null;
  if (!raw.every((row) => typeof row === 'string' && CELLS.test(row))) return null;
  return raw.some((row: string) => row !== '.'.repeat(BOX)) ? (raw as Grid) : null;
}

/** A drawing split into its glass: the body (under the face too) and the face. */
export function drawingLayers(grid: Grid): { body: Grid; face: Grid } {
  return {
    body: grid.map((row) => row.replace(/f/g, '#')),
    face: grid.map((row) => row.replace(/#/g, '.').replace(/f/g, '#')),
  };
}

/** One cell of a drawing set to `cell`. */
export function paint(grid: Grid, x: number, y: number, cell: '#' | 'f' | '.'): Grid {
  if (y < 0 || y >= BOX || x < 0 || x >= BOX || grid[y][x] === cell) return grid;
  return grid.map((row, ry) => (ry === y ? row.slice(0, x) + cell + row.slice(x + 1) : row));
}
