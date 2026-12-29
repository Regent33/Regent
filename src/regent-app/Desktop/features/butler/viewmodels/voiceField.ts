// Regent's own voice mark: a field of dots that mirrors around its middle and
// rises with the voice, breathing softly when it is quiet. A dot grows into
// place, like every other dot on the paper.
import { isDark, onThemeChange } from '@/shared/state/theme';

const [COLS, ROWS, DOT, GAPX, GAPY] = [28, 8, 5, 11, 9]; // px at scale 1
export const FIELD = { w: COLS * GAPX, h: ROWS * 2 * GAPY };

type Rgb = readonly [number, number, number];
const mix = (a: Rgb, b: Rgb, t: number): Rgb => [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, a[2] + (b[2] - a[2]) * t];
const rgb = (hex: string): Rgb => [1, 3, 5].map((i) => Number.parseInt(hex.slice(i, i + 2), 16) || 0) as unknown as Rgb;

export interface Sound {
  /** The voice now, by pitch: 0 to 255 in each bin, as an AnalyserNode gives it. */
  bins(): Uint8Array | undefined;
  speaking(): boolean;
}

/** Draws until it is stopped. The canvas is as large as its box; nothing is drawn while it is hidden. */
export function voiceField(canvas: HTMLCanvasElement, sound: Sound): () => void {
  const g = canvas.getContext('2d');
  if (g === null) return () => undefined;
  let frame = 0;
  let k = 0;
  let [accent, light]: [Rgb, Rgb] = [[0, 0, 0], [0, 0, 0]];
  const colours = () => {
    accent = rgb(getComputedStyle(document.documentElement).getPropertyValue('--accent').trim());
    // Toward white in the middle: more of it on dark paper.
    light = mix(accent, [255, 255, 255], isDark() ? 0.55 : 0.3);
  };
  colours();
  // The page wears the new theme a moment after the news of it.
  const themed = onThemeChange(() => requestAnimationFrame(colours));
  const began = performance.now();

  const draw = (now: number) => {
    frame = requestAnimationFrame(draw);
    const scale = canvas.clientWidth / FIELD.w;
    if (!scale) return;
    const d = Math.min(devicePixelRatio || 1, 2);
    if (scale !== k) [k, canvas.width, canvas.height] = [scale, FIELD.w * scale * d, FIELD.h * scale * d];
    g.setTransform(k * d, 0, 0, k * d, 0, 0);
    g.clearRect(0, 0, FIELD.w, FIELD.h);
    const bins = sound.bins();
    const loud = sound.speaking() ? 1 : 0.85;
    // A fade in place, not a movement: it stays on under reduced motion.
    const idle = 0.16 - 0.1 * Math.cos(((now - began) / 1600) * Math.PI);
    for (let c = 0; c < COLS; c++) {
      const m = c < COLS / 2 ? COLS / 2 - 1 - c : c - COLS / 2;
      const at = Math.floor((m / (COLS / 2)) * 48); // the low middle carries a voice
      const level = bins === undefined ? idle : Math.max(idle, ((bins[at]! + bins[at + 1]! + bins[at + 2]!) / 765) ** 0.8);
      const x = (c + 0.5) * GAPX;
      for (let r = 0; r < ROWS; r++) {
        const on = Math.min(1, Math.max(0, level * ROWS - r));
        const y = (r + 0.5) * GAPY;
        const far = Math.min(1, Math.max(0, (Math.hypot(x / (FIELD.w / 2) - 1, y / (FIELD.h / 2)) - 0.35) / 0.65));
        const edge = 1 - far * far * (3 - 2 * far);
        const [cr, cg, cb] = mix(light, accent, r / ROWS);
        g.fillStyle = `rgba(${cr | 0},${cg | 0},${cb | 0},${0.09 * edge * edge * (1 - on) + loud * (0.35 + 0.65 * edge) * on})`;
        const size = DOT / 2 - 1.4 * (1 - on);
        for (const side of [-1, 1]) {
          g.beginPath();
          g.arc(x, FIELD.h / 2 + side * y, size, 0, 7);
          g.fill();
        }
      }
    }
  };
  frame = requestAnimationFrame(draw);
  return () => {
    cancelAnimationFrame(frame);
    themed();
  };
}
