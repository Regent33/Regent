// One upon the other: layers, a pyramid, and what lies under the water.
import { wrap } from './lines';
import { clamp, Sheet, type Tone } from './press';

/** What lies on what: sheets of dots seen from the side, the top one teal. */
export function stack(layers: readonly { label: string; detail?: string }[]): Sheet {
  const sheet = new Sheet();
  const n = layers.length;
  const [hw, hh] = [190, 74];
  const gap = Math.max(46, Math.min(78, 380 / n));
  // From the lowest up, so each lies on the one before.
  for (let i = n - 1; i >= 0; i--) {
    sheet.part(() => {
      const cy = i * gap;
      const tone: Tone = i === 0 ? 'sea' : 'ink';
      const inside = (x: number, y: number) => 1 - Math.abs(x) / hw - Math.abs(y - cy) / hh;
      sheet.cover(`M${-hw - 8} ${cy}L0 ${cy - hh - 4}L${hw + 8} ${cy}v10L0 ${cy + hh + 16}L${-hw - 8} ${cy + 10}z`);
      sheet.field(
        [-hw, cy - hh, hw, cy + hh + 12],
        (x, y) => {
          const k = inside(x, y);
          if (k >= 0) return (i === 0 ? 0.5 : 0.34) + 0.5 * (1 - clamp(k / 0.16)) ** 1.4;
          // Its edge, toward you.
          return y > cy && inside(x, y - 10) >= 0 ? 0.95 : 0;
        },
        tone,
      );
      const l = layers[i];
      const x = hw + 92;
      const name = wrap(l.label, 260, 19, 2, 640);
      const more = l.detail === undefined ? [] : wrap(l.detail, 270, 14, 2);
      sheet.row(
        [
          [hw + 14, cy],
          [x - 14, cy],
        ],
        { size: 0.26, tone: 'soft' },
      );
      const tall = name.length * 22 + more.length * 17;
      let y = cy - tall / 2 + 11;
      for (const t of name) {
        sheet.text(x, y, t, { size: 19, weight: 640, anchor: 'start' });
        y += 22;
      }
      for (const t of more) {
        sheet.text(x, y - 2, t, { size: 14, tone: 'soft', anchor: 'start' });
        y += 17;
      }
    });
  }
  return sheet;
}

/** Levels that rest on each other; the top is what it is all for. */
export function pyramid(levels: readonly { label: string; detail?: string }[]): Sheet {
  const sheet = new Sheet();
  const n = levels.length;
  const [H, W] = [Math.min(430, n * 82), 520];
  const row = H / n;
  levels.forEach((l, i) =>
    sheet.part(() => {
      const [t, b] = [i * row, (i + 1) * row - 9];
      sheet.field(
        [-W / 2, t, W / 2, b],
        (x, y) => {
          const d = (y / H) * (W / 2) - Math.abs(x);
          return d < 0 ? 0 : (0.92 - 0.6 * (i / Math.max(1, n - 1))) * clamp(d / 18 + 0.35);
        },
        i === 0 ? 'sea' : 'ink',
      );
      const y = (t + b) / 2;
      const edge = (y / H) * (W / 2);
      const x = W / 2 + 46;
      sheet.row(
        [
          [edge + 14, y],
          [x - 14, y],
        ],
        { size: 0.24, tone: 'soft' },
      );
      const name = wrap(l.label, 250, 19, 2, 640);
      const more = l.detail === undefined ? [] : wrap(l.detail, 260, 14, 2);
      let ty = y - (name.length * 22 + more.length * 17) / 2 + 11;
      for (const s of name) {
        sheet.text(x, ty, s, { size: 19, weight: 640, anchor: 'start' });
        ty += 22;
      }
      for (const s of more) {
        sheet.text(x, ty - 2, s, { size: 14, tone: 'soft', anchor: 'start' });
        ty += 17;
      }
    }),
  );
  return sheet;
}

/** What you see, and all that carries it under water. */
export function iceberg({ above, below }: { above: string[]; below: string[] }): Sheet {
  const sheet = new Sheet();
  const [up, down] = [118, Math.max(210, below.length * 46 + 40)];
  // Its outline: half as wide as the water lets you guess.
  const half = (y: number) => {
    if (y < 0) {
      const k = clamp(1 + y / up);
      return 104 * k ** 0.8 * (1 + 0.1 * Math.sin(y / 13));
    }
    const k = clamp(y / down);
    return (128 + 96 * Math.sin(Math.PI * Math.min(0.62, k * 0.9))) * (1 - k ** 3.2) * (1 + 0.05 * Math.sin(y / 17));
  };
  const lean = (y: number) => (y < 0 ? 18 * (y / up) : 10 * Math.sin(y / 60));
  const body = (from: number, to: number, tone: Tone, strong: (x: number, y: number) => number) =>
    sheet.field(
      [-300, from, 300, to],
      (x, y) => {
        const d = half(y) - Math.abs(x - lean(y));
        return d < 0 ? 0 : strong(d, y);
      },
      tone,
    );
  sheet.part(() => {
    body(-up, -8, 'ink', (d) => 0.26 + 0.6 * (1 - clamp(d / 44)) ** 1.5);
    above.forEach((t, i) => {
      const y = -up / 2 + (i - (above.length - 1) / 2) * 30 - 6;
      sheet.row(
        [
          [half(y) + lean(y) + 12, y],
          [262, y],
        ],
        { size: 0.24, tone: 'soft' },
      );
      sheet.lines(276, y, wrap(t, 230, 17, 1, 620), { weight: 620, anchor: 'start' });
    });
  });
  sheet.part(() => {
    // The water: three rows that rock.
    for (const [k, s] of [
      [0, 0.62],
      [1, 0.4],
      [2, 0.24],
    ] as const)
      for (let x = -440; x <= 520; x += 8) {
        const edge = clamp((x + 440) / 90) * clamp((520 - x) / 90);
        const y = 2 + k * 9 + 3.4 * Math.sin(x / 34 + k * 1.3);
        if (Math.abs(x - lean(0)) > half(1) + 6) sheet.dot(x, y, s * edge, 'sea');
      }
  });
  sheet.part(() => {
    body(16, down, 'sea', (d, y) => (0.36 + 0.58 * (1 - clamp(d / 60)) ** 1.3) * (1 - 0.45 * (y / down)));
    below.forEach((t, i) => {
      const y = 44 + ((i * (down - 70)) / Math.max(1, below.length - 1 || 1)) * (below.length > 1 ? 1 : 0) + (below.length > 1 ? 0 : down / 3);
      sheet.row(
        [
          [half(y) + lean(y) + 12, y],
          [262, y],
        ],
        { size: 0.24, tone: 'soft' },
      );
      sheet.lines(276, y, wrap(t, 230, 17, 2), { anchor: 'start' });
    });
  });
  return sheet;
}
