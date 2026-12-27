'use client';
// His answer, printed while he says it: dots leave his mouth, drift over, settle
// where the letters are and grow together until the letters are solid. The
// answer is ordinary text all along. A canvas over it hides what he has not said
// yet with the paper's colour, draws the dots on their way, and opens a hole for
// each one that has landed. When the last word is out, the canvas is gone.

/** One dot takes this long to arrive, and then this long to become its letter. */
const [FLY, GROW] = [460, 260];
/** The dots of one column do not leave all at once. */
const SPREAD = 130;
/** Room around the words for dots on their way, in px. */
const [SIDE, OVER] = [150, 80];

interface Dot {
  readonly x: number;
  readonly y: number;
  readonly at: number;
  /** How much of the letter lies in this cell, as a radius of 0 to 0.5 cells. */
  readonly size: number;
  /** Where it comes from, seen from where it lands. */
  readonly from: readonly [number, number];
  readonly sway: number;
}
interface Column {
  readonly x: number;
  readonly done: number;
  readonly dots: readonly Dot[];
}
interface Line {
  readonly top: number;
  readonly right: number;
  readonly columns: readonly Column[];
}
export interface Printing {
  /** The words moved or changed size. */
  lay(): void;
  stop(): void;
}

/** `spans` are the words, `when` says at what time a letter is spoken (in ms from now). */
export function print(host: HTMLElement, spans: readonly HTMLElement[], mouth: () => readonly [number, number], when: (letter: number) => number): Printing {
  const canvas = host.appendChild(document.createElement('canvas'));
  canvas.ariaHidden = 'true';
  const g = canvas.getContext('2d')!;
  const began = performance.now();
  let [lines, pitch, ink, paper, frame]: [Line[], number, string, string, number] = [[], 4, '', '', 0];

  const lay = () => {
    const words = spans.map((s) => s.getBoundingClientRect());
    if (words.length === 0 || words[0]!.width === 0) return;
    const [home, style] = [host.getBoundingClientRect(), getComputedStyle(spans[0]!)];
    const [x0, y0] = [Math.min(...words.map((r) => r.left)), words[0]!.top];
    const [wide, tall] = [Math.max(...words.map((r) => r.right)) - x0, words.at(-1)!.bottom - y0];
    const dpr = devicePixelRatio || 1;
    const [w, h] = [wide + SIDE * 2, tall + OVER * 2];
    Object.assign(canvas.style, { left: `${x0 - home.left - SIDE}px`, top: `${y0 - home.top - OVER}px`, width: `${w}px`, height: `${h}px` });
    [canvas.width, canvas.height] = [Math.round(w * dpr), Math.round(h * dpr)];
    g.setTransform(dpr, 0, 0, dpr, SIDE * dpr, OVER * dpr);
    ink = style.color;
    paper = getComputedStyle(document.documentElement).getPropertyValue('--paper');
    pitch = Math.max(3.2, parseFloat(style.fontSize) / 9.5);

    // The words once more, small: four pixels a cell say how much ink it holds.
    const k = 4 / pitch;
    const small = new OffscreenCanvas(Math.ceil((wide + pitch * 2) * k), Math.ceil((tall + pitch) * k)).getContext('2d', { willReadFrequently: true })!;
    small.scale(k, k);
    small.font = `${style.fontWeight} ${style.fontSize} ${style.fontFamily}`;
    small.letterSpacing = style.letterSpacing;
    const up = small.measureText('x').fontBoundingBoxAscent;
    spans.forEach((s, i) => small.fillText(s.textContent!, words[i]!.left - x0, words[i]!.top - y0 + up));
    const { data, width, height } = small.getImageData(0, 0, small.canvas.width, small.canvas.height);
    const covered = (i: number, j: number) => {
      let sum = 0;
      for (let y = j * 4; y < Math.min(height, j * 4 + 4); y++) for (let x = i * 4; x < Math.min(width, i * 4 + 4); x++) sum += data[(y * width + x) * 4 + 3]!;
      return sum / 4080;
    };

    const [mx, my] = mouth();
    lines = [];
    let [letter, before, row] = [0, 0, -1];
    const cell = (x: number) => Math.max(0, Math.floor((x - x0) / pitch));
    const high = parseFloat(style.lineHeight);
    spans.forEach((s, n) => {
      const r = words[n]!;
      const on = Math.round((r.top - y0) / high);
      // A line begins at its first word: what stands before it was said earlier.
      if (on !== row) [row, before] = [on, cell(r.left)];
      const middle = r.top - y0 + r.height / 2;
      const [j0, j1] = [Math.floor((middle - high / 2) / pitch), Math.floor((middle + high / 2) / pitch)];
      const [a, b] = [r.left - x0, r.right - x0];
      const line = (lines[on] ??= { top: j0 * pitch, right: 0, columns: [] }) as { top: number; right: number; columns: Column[] };
      const [length, first] = [s.textContent!.length, letter];
      for (let i = before; i < Math.ceil(b / pitch) + 1; i++) {
        const said = when(first + (Math.min(b, Math.max(a, (i + 0.5) * pitch)) - a) / (b - a) * length) - FLY - GROW * 0.6;
        const dots: Dot[] = [];
        for (let j = j0; j < j1; j++) {
          const ink = covered(i, j);
          if (ink < 0.05) continue;
          const [x, y] = [(i + 0.5) * pitch, (j + 0.5) * pitch];
          const [dx, dy] = [mx - x0 - x, my - y0 - y];
          const [far, luck] = [Math.hypot(dx, dy), chance(i * 131 + j * 17)];
          const back = (Math.min(far * 0.55, 135) * (0.55 + 0.45 * luck)) / far;
          dots.push({ x, y, at: said + SPREAD * chance(i * 7 + j * 311), size: Math.sqrt(ink) * 0.5, from: [dx * back, dy * back], sway: (luck - 0.5) * 34 });
        }
        line.columns.push({ x: i * pitch, done: said + SPREAD + FLY + GROW, dots });
        line.right = (i + 1) * pitch;
      }
      before = Math.ceil(b / pitch) + 1;
      letter += length + 1;
    });
    // The next line starts where this one ends, so nothing shows between them.
    lines = lines.filter(Boolean);
    cancelAnimationFrame(frame);
    draw(performance.now());
  };

  const draw = (time: number) => {
    const now = time - began;
    g.clearRect(-SIDE, -OVER, canvas.width, canvas.height);
    let more = false;
    const [flying, landed] = [new Path2D(), new Path2D()];
    g.fillStyle = paper;
    lines.forEach((line, n) => {
      const next = line.columns.findIndex((c) => c.done > now);
      if (next < 0) return;
      more = true;
      const top = n === 0 ? line.top - 4 : line.top;
      const under = lines[n + 1]?.top ?? line.top + 400;
      g.fillRect(line.columns[next]!.x, top, line.right - line.columns[next]!.x + 6, Math.min(under - top, pitch * 14));
      for (let i = next; i < line.columns.length; i++) {
        const { dots, done } = line.columns[i]!;
        if (now < done - SPREAD - FLY - GROW) break;
        for (const { x, y, at, size, from, sway } of dots) {
          const q = (now - at) / FLY;
          if (q <= 0) continue;
          if (q < 1) {
            const left = (1 - q) ** 3;
            const [cx, cy] = [x + from[0] * left, y + from[1] * left + sway * left * (1 - left) * 2.4];
            const r = pitch * size * Math.min(1, 0.25 + q * 1.6);
            flying.moveTo(cx + r, cy);
            flying.arc(cx, cy, r, 0, 7);
          } else {
            const grown = Math.min(1, (now - at - FLY) / GROW);
            const r = pitch * (size + (0.76 - size) * grown * grown * (3 - 2 * grown));
            landed.moveTo(x + r, y);
            landed.arc(x, y, r, 0, 7);
          }
        }
      }
    });
    if (!more) return canvas.remove();
    g.globalCompositeOperation = 'destination-out';
    g.fill(landed);
    g.globalCompositeOperation = 'source-over';
    g.fillStyle = ink;
    g.fill(flying);
    frame = requestAnimationFrame(draw);
  };
  lay();
  return {
    lay: () => canvas.isConnected && lay(),
    stop() {
      cancelAnimationFrame(frame);
      canvas.remove();
    },
  };
}

/** The same "random" number every time, so a resize does not shuffle the dots. */
const chance = (n: number) => {
  const v = Math.sin(n * 12.9898) * 43758.5453;
  return v - Math.floor(v);
};
