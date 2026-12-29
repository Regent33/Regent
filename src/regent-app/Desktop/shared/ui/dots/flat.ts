// The dots without a graphics card (some virtual machines and remote desktops):
// every picture stands there as it is meant to look, and nothing in it moves.
import type { DotsEngine } from './engine';
import type { Picture } from './grid';

/** His eyes look here, in cells, when there is nothing to follow (engine.ts). */
const LOOK = [1.6, -0.4] as const;

const smooth = (from: number, to: number, x: number) => {
  const k = Math.min(1, Math.max(0, (x - from) / (to - from)));
  return k * k * (3 - 2 * k);
};

/** How big the dot at `x`, `y` is, in px: the shader's eyes, open and still. */
export function dotAt({ grid, eyes, ink, lens, radii }: Picture, n: number, x: number, y: number): number {
  const [size, eye] = [radii[n]!, lens?.[n] ?? 0];
  if (eye === 0 || eyes === undefined) return size;
  const bare = eye > 2; // hers: no glasses, bigger pupils
  const [ex, ey] = eyes[(eye - 1) % 2]!;
  const [dx, dy] = [(x - ex) / grid.pitch - LOOK[0], (y - ey) / grid.pitch - LOOK[1]];
  const pupil = 1 - smooth(0.8, 1.15, Math.hypot(dx / 1.7, dy / 3.6) / (bare ? 1.45 : 1));
  return ink ? Math.max(size, pupil * grid.pitch * 0.5) : size * (1 - pupil);
}

export function flatDots(canvas: HTMLCanvasElement): DotsEngine | undefined {
  const pen = canvas.getContext('2d');
  if (pen === null) return undefined;
  const nothing = () => undefined;
  return {
    show(picture) {
      const { cols, rows, pitch, left, top, width, height, dpr } = picture.grid;
      [canvas.width, canvas.height] = [Math.round(width * dpr), Math.round(height * dpr)];
      Object.assign(canvas.style, { width: `${width}px`, left: `calc(50% - ${width / 2}px)` });
      pen.scale(dpr, dpr);
      pen.fillStyle = `rgb(${picture.color.map((c) => Math.round(c * 255)).join(' ')})`;
      pen.beginPath();
      for (let j = 0, n = 0; j < rows; j++) {
        for (let i = 0; i < cols; i++, n++) {
          const [x, y] = [left + (i + 0.5) * pitch, top + (j + 0.5) * pitch];
          const r = dotAt(picture, n, x, y);
          if (r <= 0.05) continue;
          pen.moveTo(x + r, y);
          pen.arc(x, y, r, 0, Math.PI * 2);
        }
      }
      pen.fill();
    },
    point: nothing,
    watch: nothing,
    work: nothing,
    speak: nothing,
    move: nothing,
    pulse: nothing,
    stop: nothing,
  };
}
