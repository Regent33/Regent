// Keeps a Print alive on its canvas: its dots swell in piece by piece, breathe,
// let a signal run along every arrow, lean toward the pointer, and glide to
// their new places when the diagram grows or changes. One clock drives every
// diagram in sight; what is out of sight costs nothing.
import { P, type Pen, type Print, STRIDE, TONES, type Tone } from './print/press';

type Tick = (now: number) => void;
const clock = { on: new Set<Tick>(), frame: 0 };
function run(now: number): void {
  clock.frame = clock.on.size > 0 ? requestAnimationFrame(run) : 0;
  for (const tick of clock.on) tick(now);
}
/** Calls `tick` before every picture until the returned function is called. */
export function onEachPicture(tick: Tick): () => void {
  clock.on.add(tick);
  clock.frame ||= requestAnimationFrame(run);
  return () => void clock.on.delete(tick);
}
/** Runs `tick` only while `el` is on screen. */
export function whileInSight(el: Element, tick: Tick): () => void {
  let stop: (() => void) | undefined;
  const seen = new IntersectionObserver(([entry]) => {
    stop?.();
    stop = entry.isIntersecting ? onEachPicture(tick) : undefined;
  });
  seen.observe(el);
  return () => {
    seen.disconnect();
    stop?.();
  };
}

const NAMES: Record<Tone, string> = { ink: '--text-primary', soft: '--text-tertiary', sea: '--accent', paper: '--paper' };
/** The colours an element stands in, read again only when the theme turns. */
export function colorsOf(el: Element, changed: () => void): { readonly now: Record<Tone, string>; stop: () => void } {
  const read = () => {
    const style = getComputedStyle(el);
    return Object.fromEntries(TONES.map((t) => [t, style.getPropertyValue(NAMES[t]).trim()])) as Record<Tone, string>;
  };
  const it = { now: read(), stop: () => undefined as void };
  const again = () => { it.now = read(); changed(); };
  const root = new MutationObserver(again);
  root.observe(document.documentElement, { attributes: true, attributeFilter: ['data-theme'] });
  const dark = matchMedia('(prefers-color-scheme: dark)');
  dark.addEventListener('change', again);
  it.stop = () => { root.disconnect(); dark.removeEventListener('change', again); };
  return it;
}

/** From one piece to the next, how long one swells, and how long all may take, in ms. */
const [STEP, SWELL, WHOLE] = [70, 520, 1100];
const GLIDE = 420;
/** A signal's speed in units a second, and the rest between two. */
const [SPEED, REST] = [120, 150];
/** Between two pictures, in ms, while nothing but breath moves; and while something does. */
const [CALM, LIVELY] = [32, 15];
const REACH = 74;

const ease = (k: number) => 1 - (1 - Math.min(1, Math.max(0, k))) ** 3;

export interface Alive {
  /** The same diagram, grown or changed. */
  update(next: Print): void;
  /** Shows one piece before the others; none: all alike. */
  light(piece: number | undefined): void;
  /** It is shown this much larger by whoever holds it: the dots stay sharp. */
  zoom(k: number): void;
  stop(): void;
}

export function alive(canvas: HTMLCanvasElement, words: SVGSVGElement, first: Print, still: boolean): Alive {
  const pen = canvas.getContext('2d')!;
  let print = first;
  let born: number[] = [];
  /** Where each piece still stands away from its place, and since when. */
  let from: { x: number; y: number }[] = [];
  let [since, last, dirty] = [-1e9, 0, true];
  let lit: number | undefined;
  let glow: number[] = [];
  let pointer: readonly [number, number] | undefined;
  let near = 0;
  let large = 1;
  const colors = colorsOf(canvas, () => (dirty = true));
  const start = performance.now();

  const write = (fresh: (i: number) => boolean) => {
    const [l, t, w, h] = print.box;
    words.setAttribute('viewBox', `${l} ${t} ${w} ${h}`);
    words.innerHTML = print.pieces.map((p, i) => `<g data-piece="${i}"${fresh(i) && !still ? ` class="fresh" style="--at:${Math.round(born[i] - performance.now())}ms"` : ''}>${p.over}</g>`).join('');
  };
  const begin = (list: readonly number[]) => {
    const step = Math.min(STEP, WHOLE / Math.max(1, list.length));
    list.forEach((i, k) => (born[i] = performance.now() + k * step));
  };
  begin(print.pieces.map((_, i) => i));
  write(() => true);

  const paint = (now: number) => {
    const [bl, bt, bw, bh] = print.box;
    const [cw, ch] = [canvas.clientWidth, canvas.clientHeight];
    if (cw === 0) return;
    const sharp = (devicePixelRatio || 1) * large;
    const [pw, ph] = [Math.round(cw * sharp), Math.round(ch * sharp)];
    if (canvas.width !== pw || canvas.height !== ph) [canvas.width, canvas.height] = [pw, ph];
    const k = pw / bw;
    const t = (now - start) / 1000;
    pen.setTransform(1, 0, 0, 1, 0, 0);
    pen.clearRect(0, 0, pw, ph);
    pen.setTransform(k, 0, 0, k, -bl * k, -bt * k + (ph - bh * k) / 2);
    const away = still ? 0 : (1 - ease((now - since) / GLIDE));
    const open = [false, false, false, false];
    const path: Path2D[] = [];
    const flush = () => {
      for (let i = 0; i < 4; i++) {
        if (!open[i]) continue;
        pen.fillStyle = colors.now[TONES[i]];
        pen.fill(path[i]);
        open[i] = false;
      }
    };
    const put = (x: number, y: number, r: number, tone: number) => {
      if (!open[tone]) [path[tone], open[tone]] = [new Path2D(), true];
      path[tone].moveTo(x + r, y);
      path[tone].arc(x, y, r, 0, 6.2832);
    };
    print.pieces.forEach((piece, n) => {
      const shown = still ? 1 : ease((now - (born[n] ?? 0)) / SWELL);
      if (shown <= 0) return;
      const [ox, oy] = [(from[n]?.x ?? 0) * away, (from[n]?.y ?? 0) * away];
      if (piece.cover !== undefined) {
        flush();
        pen.fillStyle = colors.now.paper;
        pen.globalAlpha = shown;
        pen.fill(new Path2D(piece.cover));
        pen.globalAlpha = 1;
      }
      const want = lit === undefined || lit === n ? 1 : 0.62;
      glow[n] = still ? want : (glow[n] ?? 1) + (want - (glow[n] ?? 1)) * 0.16;
      const size = (P / 2) * shown * glow[n] * (lit === n ? 1.08 : 1);
      const d = piece.dots;
      const beat = t - n * 0.32;
      for (let i = 0; i < d.length; i += STRIDE) {
        const [x, y] = [d[i] + ox, d[i + 1] + oy];
        let s = d[i + 2];
        if (!still) {
          s *= 1 + 0.1 * Math.sin(t * 1.25 - x * 0.017 - y * 0.012);
          if (d[i + 4] >= 0 && shown === 1) {
            const span = d[i + 5] + REST;
            const off = d[i + 4] - ((((beat * SPEED) % span) + span) % span);
            if (off > -34 && off < 12) s += 0.62 * Math.exp(-(off * off) / (off < 0 ? 230 : 40));
          }
          if (near > 0.01 && pointer !== undefined) {
            const [dx, dy] = [x - pointer[0], y - pointer[1]];
            const far = dx * dx + dy * dy;
            if (far < REACH * REACH) s *= 1 + 0.5 * near * (1 - far / (REACH * REACH));
          }
        }
        const r = s * size;
        if (r * k > 0.2) put(x, y, r, d[i + 3]);
      }
      const move: Pen = (x, y, s, tone = 'ink') => put(x + ox, y + oy, Math.max(0, s * size), TONES.indexOf(tone));
      for (const draw of piece.live) draw(still ? 0.6 : t, move);
      const group = words.children[n] as SVGGElement | undefined;
      if (group !== undefined && (away > 0 || group.dataset.away !== undefined)) {
        group.style.translate = away > 0 ? `${ox}px ${oy}px` : '';
        if (away > 0) group.dataset.away = '';
        else delete group.dataset.away;
      }
    });
    flush();
  };

  const busy = (now: number) => now - since < GLIDE || now - Math.max(...born, 0) < SWELL + 60 || (near > 0.01 && near < 0.99);
  const moves = () => print.pieces.some((p) => p.live.length > 0);
  const tick = (now: number) => {
    near += ((pointer === undefined ? 0 : 1) - near) * 0.14;
    if (still ? !dirty : now - last < (busy(now) || moves() ? LIVELY : CALM)) return;
    [last, dirty] = [now, false];
    paint(now);
  };
  const sight = whileInSight(canvas, tick);
  const sized = new ResizeObserver(() => (dirty = true));
  sized.observe(canvas);
  const box = words.parentElement!;
  const over = (e: PointerEvent) => {
    const r = canvas.getBoundingClientRect();
    const [l, t, w, h] = print.box;
    pointer = [l + ((e.clientX - r.left) / r.width) * w, t + ((e.clientY - r.top) / r.height) * h];
  };
  const gone = () => (pointer = undefined);
  if (!still) { box.addEventListener('pointermove', over); box.addEventListener('pointerleave', gone); }

  return {
    update(next) {
      const [now, before] = [performance.now(), print];
      const [a, b] = [before.box, next.box];
      const away = 1 - ease((now - since) / GLIDE);
      // The picture may be shown at another size now; what counts is where a piece stood on screen.
      const scale = canvas.clientWidth > 0 ? next.box[2] / before.box[2] : 1;
      from = next.pieces.map((p, i) => {
        const old = before.pieces[i];
        if (old === undefined) return { x: 0, y: 0 };
        const at = (v: number, o: number, edge: 0 | 1) => (v + o * away - a[edge]) * scale + b[edge];
        return { x: at(old.middle[0], from[i]?.x ?? 0, 0) - p.middle[0], y: at(old.middle[1], from[i]?.y ?? 0, 1) - p.middle[1] };
      });
      print = next;
      const known = before.pieces.length;
      born = next.pieces.map((_, i) => born[i] ?? now);
      begin(next.pieces.flatMap((_, i) => (i >= known ? [i] : [])));
      glow = glow.slice(0, next.pieces.length);
      [since, dirty] = [now, true];
      write((i) => i >= known);
      if (lit !== undefined) this.light(lit);
    },
    light(piece) {
      lit = piece;
      dirty = true;
      words.toggleAttribute('data-lit', piece !== undefined);
      [...words.children].forEach((g, i) => g.classList.toggle('lit', i === piece));
    },
    zoom(k) {
      large = Math.min(3, Math.max(1, Math.ceil(k * 2) / 2));
      dirty = true;
    },
    stop() {
      sight();
      sized.disconnect();
      colors.stop();
      box.removeEventListener('pointermove', over);
      box.removeEventListener('pointerleave', gone);
    },
  };
}
