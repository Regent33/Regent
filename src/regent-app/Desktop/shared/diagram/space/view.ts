// One look at a scene on a canvas: nearer dots are larger, dots that look away
// or stand behind something are gone, and names keep apart.
import type { Tone } from '../print/press';
import type { Scene, V } from './scene';

export interface Look {
  yaw: number;
  pitch: number;
}

interface Seen {
  x: number;
  y: number;
  r: number;
  tone: Tone;
  z: number;
}

interface Said {
  side?: 1 | -1;
  half: number;
  x: number;
  y: number;
  z: number;
  show: number;
  text: string;
  size: number;
  weight: number;
  tone: Tone;
}

const FAR = 4.6;

/** Where the light comes from, seen from the reader: over the left shoulder. */
const LIGHT: V = [-0.42, 0.68, 0.6];

/** The dots of a scene as they stand on the paper. `unit` is px for 1 in space; a dot of size 1 is `dot` px wide in the middle. */
export function project(scene: Scene, look: Look, unit: number, dot: number, light: boolean): { dots: Seen[]; words: Said[] } {
  const [cy, sy, cp, sp] = [Math.cos(look.yaw), Math.sin(look.yaw), Math.cos(look.pitch), Math.sin(look.pitch)];
  const at = ([x, y, z]: V): V => {
    const [a, b] = [x * cy + z * sy, -x * sy + z * cy];
    return [a, y * cp - b * sp, y * sp + b * cp];
  };
  // Where the eye is in the scene's own axes, for asking what stands between it and a dot.
  const eye: V = [-sy * cp * FAR, sp * FAR, cy * cp * FAR];
  const dots: Seen[] = [];
  for (const d of scene.dots) {
    const [x, y, z] = at(d.at);
    const near = FAR / (FAR - z);
    let size = d.s;
    if (d.n !== undefined) {
      const n = at(d.n);
      const facing = (n[0] * -x + n[1] * -y + n[2] * (FAR - z)) / FAR;
      if (!d.back && facing <= 0.02) continue;
      // On white paper the shade is ink; on black paper the light is.
      const lit = Math.max(0, (d.back && facing < 0 ? -1 : 1) * (n[0] * LIGHT[0] + n[1] * LIGHT[1] + n[2] * LIGHT[2]));
      if (!d.even) size *= light ? 0.32 + 0.58 * (1 - lit) : 0.3 + 0.66 * lit;
    }
    const way: V = [eye[0] - d.at[0], eye[1] - d.at[1], eye[2] - d.at[2]];
    if (scene.solids.some((s) => s.part !== d.part && s.hit(d.at, way))) continue;
    dots.push({ x: x * near * unit, y: -y * near * unit, r: (size * near ** 1.6 * dot) / 2, tone: d.tone, z });
  }
  const words = scene.words.map((w): Said => {
    const [x, y, z] = at(w.at);
    const near = FAR / (FAR - z);
    const n = w.n === undefined ? 1 : at(w.n)[2];
    return {
      side: w.side,
      half: (w.half ?? 0) * unit * near,
      x: x * near * unit,
      y: -y * near * unit,
      z,
      show: Math.min(1, Math.max(0, w.both ? Math.abs(n) * 5 - 2.6 : n * 4)),
      text: w.text,
      size: w.size ?? 16,
      weight: w.weight ?? 560,
      tone: w.tone ?? 'ink',
    };
  });
  return { dots, words };
}

/** Names left and right of the whole thing, each with a row of dots to its place. They keep apart from each other. */
function beside(pen: CanvasRenderingContext2D, all: readonly Said[], out: number, edge: number, color: (t: Tone) => string, swell: number): void {
  pen.globalAlpha = Math.min(1, Math.max(0, swell * 2 - 1));
  for (const side of [-1, 1] as const) {
    const mine = all.filter((o) => o.side === side).sort((a, b) => a.y - b.y);
    const at = mine.map((o) => o.y);
    for (let round = 0; round < 12; round++)
      for (let i = 1; i < at.length; i++) {
        const lack = mine[i].size * 1.85 - (at[i] - at[i - 1]);
        if (lack > 0) {
          at[i - 1] -= lack / 2;
          at[i] += lack / 2;
        }
      }
    mine.forEach((o, i) => {
      pen.font = pen.font.replace(/^\S+ \S+/, `${o.weight} ${o.size}px`);
      const long = pen.measureText(o.text).width;
      const x = side * Math.min(out, edge - long - 14);
      const [ax, ay, bx, by] = [o.x + side * o.half, o.y, x - side * 9, at[i]];
      const many = Math.max(1, Math.round(Math.hypot(bx - ax, by - ay) / 8));
      for (const [grow, tone] of [
        [2.6, 'paper'],
        [0, 'soft'],
      ] as const) {
        pen.fillStyle = color(tone);
        pen.beginPath();
        for (let k = 0; k <= many; k++) {
          const [px, py, r] = [ax + ((bx - ax) * k) / many, ay + ((by - ay) * k) / many, (k === 0 ? 3.4 : 1.25) + grow];
          pen.moveTo(px + r, py);
          pen.arc(px, py, r, 0, 6.2832);
        }
        pen.fill();
      }
      pen.textAlign = side === 1 ? 'left' : 'right';
      pen.fillStyle = color(o.tone);
      pen.fillText(o.text, x, at[i]);
    });
  }
  pen.textAlign = 'center';
  pen.globalAlpha = 1;
}

/** Draws one look of the scene; `swell` 0..1 lets the dots grow in from the middle. */
export function paint(canvas: HTMLCanvasElement, scene: Scene, look: Look, colors: Record<Tone, string>, swell = 1, zoom = 1): void {
  const pen = canvas.getContext('2d')!;
  const [w, h] = [canvas.clientWidth, canvas.clientHeight];
  const sharp = window.devicePixelRatio || 1;
  const [pw, ph] = [Math.round(w * sharp), Math.round(h * sharp)];
  if (canvas.width !== pw || canvas.height !== ph) [canvas.width, canvas.height] = [pw, ph];
  const family = 'Archivo, sans-serif';
  const color = (t: Tone) => colors[t];
  const paper = colors.paper;
  // The canvas writes any colour as #rrggbb.
  pen.fillStyle = paper;
  const light = parseInt(String(pen.fillStyle).slice(1, 3), 16) > 127;
  const unit = Math.min(w / 2.75, h / 2.5) * (scene.zoom ?? 1) * zoom;
  // Words grow a little with the drawing, so they can be read across a room on a call.
  const large = Math.min(1.45, Math.max(1, unit / 215));
  const { dots, words } = project(scene, look, unit, unit * 0.0385, light);
  for (const o of words) o.size *= large;
  pen.setTransform(sharp, 0, 0, sharp, 0, 0);
  pen.clearRect(0, 0, w, h);
  pen.translate(w / 2, h / 2);
  for (const tone of ['soft', 'ink', 'sea'] as const) {
    pen.fillStyle = color(tone);
    pen.beginPath();
    for (const d of dots) {
      if (d.tone !== tone) continue;
      const k = swell >= 1 ? 1 : Math.min(1, Math.max(0, swell * 2.1 - Math.hypot(d.x, d.y) / unit));
      const r = d.r * k * (2 - k);
      if (r < 0.18) continue;
      pen.moveTo(d.x + r, d.y);
      pen.arc(d.x, d.y, r, 0, 6.2832);
    }
    pen.fill();
  }
  // Words last, each with paper around its letters; one that would lie on another steps back.
  pen.textAlign = 'center';
  pen.textBaseline = 'middle';
  pen.lineJoin = 'round';
  const kept: number[][] = [];
  pen.font = `560 16px ${family}`;
  beside(
    pen,
    words.filter((o) => o.side !== undefined),
    (scene.reach ?? 1) * unit + 34,
    w / 2,
    color,
    swell,
  );
  for (const o of words.filter((q) => q.side === undefined).sort((a, b) => b.weight - a.weight || b.z - a.z)) {
    pen.font = `${o.weight} ${o.size}px ${family}`;
    const half = pen.measureText(o.text).width / 2;
    const x = Math.max(-w / 2 + half + 6, Math.min(w / 2 - half - 6, o.x));
    const box = [x - half - 3, o.y - o.size * 0.62, x + half + 3, o.y + o.size * 0.62];
    if (o.show <= 0.02 || kept.some((b) => box[0] < b[2] && b[0] < box[2] && box[1] < b[3] && b[1] < box[3])) continue;
    kept.push(box);
    pen.globalAlpha = o.show * Math.min(1, Math.max(0, swell * 2 - 1));
    pen.strokeStyle = paper;
    pen.lineWidth = 7;
    pen.strokeText(o.text, x, o.y);
    pen.fillStyle = color(o.tone);
    pen.fillText(o.text, x, o.y);
    pen.globalAlpha = 1;
  }
}
