import { expect, test } from 'bun:test';
import {
  BLANK,
  BOX,
  COLORS,
  FACES,
  SHAPES,
  defaultLook,
  drawingLayers,
  faceAt,
  paint,
  parseDrawing,
  parseLook,
  parsePicture,
  type Face,
  type Shape,
} from './characters';
import { offCentre, pivots } from './AgentCharacter';
import { glassParts } from './shades';

const shapes = Object.keys(SHAPES) as Shape[];
const faces = Object.keys(FACES) as Face[];

test('the household comes in many shapes and sizes, each in the box', () => {
  expect(shapes.length).toBeGreaterThanOrEqual(12);
  const sizes = new Set(shapes.map((s) => `${SHAPES[s].grid[0].length}x${SHAPES[s].grid.length}`));
  expect(sizes.size).toBeGreaterThan(4);
  for (const s of shapes) {
    const { grid } = SHAPES[s];
    expect(grid.every((row) => row.length === grid[0].length)).toBe(true);
    expect(grid[0].length).toBeLessThanOrEqual(BOX);
    expect(grid.length).toBeLessThanOrEqual(BOX);
  }
});

test('every face sits wholly on every body', () => {
  for (const s of shapes) {
    const body = SHAPES[s].grid;
    for (const f of faces) {
      const { x, y } = faceAt(s, f);
      FACES[f].grid.forEach((row, fy) =>
        [...row].forEach((c, fx) => {
          if (c === '.') return;
          expect(`${s}/${f}:${body[y + fy]?.[x + fx] ?? 'off'}`).toBe(`${s}/${f}:#`);
        }),
      );
    }
  }
});

test('a name always gets the same look, and names spread across looks', () => {
  expect(defaultLook('Planner')).toEqual(defaultLook('Planner'));
  const looks = new Set(['Drafter', 'Planner', 'Reviewer', 'Coder', 'Scout', 'Writer'].map((n) => JSON.stringify(defaultLook(n))));
  expect(looks.size).toBeGreaterThan(3);
});

test('only a whole, known look is read back from storage', () => {
  expect(parseLook({ shape: 'crown', color: 'teal', face: 'monocle' })).toEqual({ shape: 'crown', color: 'teal', face: 'monocle' });
  expect(parseLook({ shape: 'drawn:k3x9', color: 'teal', face: 'eyes' })?.shape).toBe('drawn:k3x9');
  expect(parseLook({ shape: 'crown', color: 'teal' })).toBeNull();
  expect(parseLook({ shape: 'heart', color: 'teal', face: 'shades' })).toBeNull();
  expect(parseLook({ shape: 'toString', color: 'teal', face: 'shades' })).toBeNull();
  expect(parseLook({ shape: 'drawn:../x', color: 'teal', face: 'shades' })).toBeNull();
  expect(parseLook('crown')).toBeNull();
  expect(Object.keys(COLORS).length).toBeGreaterThanOrEqual(8);
});

test('a drawing is painted cell by cell, split into body and face, and checked on read', () => {
  let g = paint(BLANK, 3, 4, '#');
  g = paint(g, 4, 4, 'f');
  expect(paint(g, 99, 0, '#')).toBe(g);
  const { body, face } = drawingLayers(g);
  expect(body[4].slice(3, 5)).toBe('##');
  expect(face[4].slice(3, 5)).toBe('.#');
  expect(parseDrawing(g)).toEqual(g);
  expect(parseDrawing(BLANK)).toBeNull();
  expect(parseDrawing([...g.slice(1), 'x'.repeat(BOX)])).toBeNull();
  expect(parseDrawing(g.slice(1))).toBeNull();
});

test('a kept picture is a photo or a known look, with the drawing it wears', () => {
  const photo = 'data:image/jpeg;base64,/9j/4AAQ==';
  expect(parsePicture({ photo })).toEqual({ picture: { photo } });
  const look = { shape: 'drawn:k3x9', color: 'teal', face: 'eyes' };
  const drawing = paint(BLANK, 3, 3, '#');
  expect(parsePicture({ ...look, drawing })).toEqual({ picture: look, drawing });
  expect(parsePicture({ ...look, drawing: ['x'] })).toEqual({ picture: look });
  // Nothing that could load from elsewhere or run.
  for (const bad of ['https://x.example/a.png', 'data:image/svg+xml;base64,AAAA', 'data:image/png;base64,A"A', '']) {
    expect(parsePicture({ photo: bad })).toBeNull();
  }
  for (const bad of [null, 'teapot', {}, { shape: 'crown' }]) expect(parsePicture(bad)).toBeNull();
});

test('one that stands alone is moved to the middle of its box', () => {
  const at = (grid: readonly string[], x: number, y: number) => offCentre({ parts: glassParts(grid), x, y });
  // Four rows on the floor of the box: five up.
  expect(at(['##', '##', '##', '##'], 6, BOX - 4)).toEqual([0, 5]);
  // Drawn in the upper left corner of an otherwise empty box.
  expect(at(paint(BLANK, 0, 0, '#'), 0, 0)).toEqual([-6, -6]);
  expect(at(BLANK, 0, 0)).toEqual([0, 0]);
});

test('what moves turns about its own foot and eyes, wherever they are in the box', () => {
  const body = { parts: glassParts(['####', '####', '####', '####', '####', '####', '####']), x: 5, y: BOX - 7 };
  const face = { parts: glassParts(['##', '##']), x: 6, y: BOX - 5 };
  // On the floor of the box: half as tall as it, its middle at 7 of 14 cells.
  expect(pivots(body, face, [0, 0])).toEqual({ '--agent-foot': '50% 100%', '--agent-eyes': '50% 71.429%', '--agent-tall': '0.5' });
  // Moved to the middle, everything moves along and the hop stays as high.
  expect(pivots(body, face, offCentre(body))).toEqual({ '--agent-foot': '50% 78.571%', '--agent-eyes': '50% 50%', '--agent-tall': '0.5' });
});
