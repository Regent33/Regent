// Regent's dotted portrait as two small drawings for the page a browser shows
// after a sign-in: dark dots for a light page, light dots for a dark one.
//   bun scripts/tools/sign-in-page/art.ts
// Dots of one size side by side are one line, dashed so that only its round
// ends show. That makes 5,000 dots a few kilobytes.
import { writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { portrait } from '../../../src/regent-app/Desktop/shared/ui/dots/face';
import { dotAt } from '../../../src/regent-app/Desktop/shared/ui/dots/flat';
import { COLS, ROWS } from '../../../src/regent-app/Desktop/shared/ui/dots/portrait';

const [cols, rows] = [(COLS + 6) | 1, ROWS];
const grid = { width: cols, height: rows, dpr: 1, pitch: 1, cols, rows, left: 0, top: 0 };
const folder = join(import.meta.dir, '../../../src/crates/regent-tools/src/infra/connectors/auth/page');

for (const [name, ink] of [['day', true], ['night', false]] as const) {
  const him = portrait({ grid, radii: new Float32Array(cols * rows), ink, color: [0, 0, 0] });
  const lines = new Map<number, string>();
  for (let j = 0; j < rows; j++) {
    const size = (i: number) => (i < cols ? Math.round(dotAt(him, j * cols + i, i + 0.5, j + 0.5) * 20) : 0);
    for (let i = 0; i < cols; ) {
      const [from, now] = [i, size(i)];
      while (size(i) === now && i < cols) i++;
      if (now > 0) lines.set(now, `${lines.get(now) ?? ''}M${from} ${j}h${i - from - 1}.1`);
    }
  }
  const paths = [...lines].sort(([a], [b]) => a - b).map(([size, d]) => `<path stroke-width="${size / 10}" d="${d}"/>`);
  const svg = `<svg class="${name}" viewBox="-0.5 -0.5 ${cols} ${rows}" aria-hidden="true">${paths.join('')}</svg>\n`;
  writeFileSync(join(folder, `${name}.svg`), svg);
  console.log(name, svg.length, 'bytes,', lines.size, 'sizes');
}
