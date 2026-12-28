// The dots on the skin of a box, a ball, a cylinder, a cone, a pyramid and a ring.
import type { Dot, Part, V } from './scene';

const TAU = 2 * Math.PI;

/** The dots on a shape's skin, about `gap` apart. x: right, y: up, z: toward you; `at` is the middle. */
export function skin({ shape, at = [0, 0, 0], size: [w, h, d], tone = 'ink', clear = false }: Part, gap: number, part: number): Dot[] {
  const out: Dot[] = [];
  const put = (x: number, y: number, z: number, n: V, s = 1) =>
    out.push({ at: [at[0] + x, at[1] + y, at[2] + z], n, s: clear ? s * 0.42 : s, tone, part, back: clear });
  const steps = (l: number) => Math.max(1, Math.round(l / gap));
  const disc = (y: number, r: number, rz: number, up: number) => {
    for (let k = Math.round(r / gap); k >= 0; k--) {
      const q = k / Math.max(1, Math.round(r / gap));
      const many = Math.max(1, steps(TAU * r * q));
      for (let i = 0; i < many; i++) put(r * q * Math.cos((TAU * i) / many), y, rz * q * Math.sin((TAU * i) / many), [0, up, 0], q > 0.97 ? 1.22 : 1);
    }
  };
  if (shape === 'box') {
    const face = (a: number, b: number, spot: (u: number, v: number) => V, n: V) => {
      const [p, q] = [steps(a), steps(b)];
      for (let i = 0; i <= p; i++)
        for (let j = 0; j <= q; j++) {
          const [x, y, z] = spot((i / p - 0.5) * a, (j / q - 0.5) * b);
          put(x, y, z, n, i === 0 || j === 0 || i === p || j === q ? 1.22 : 1);
        }
    };
    for (const s of [1, -1]) {
      face(w, h, (u, v) => [u, v, (s * d) / 2], [0, 0, s]);
      face(d, h, (u, v) => [(s * w) / 2, v, u], [s, 0, 0]);
      face(w, d, (u, v) => [u, (s * h) / 2, v], [0, s, 0]);
    }
  } else if (shape === 'ball') {
    // Evenly spread, like seeds on a sunflower.
    const many = Math.round((Math.PI * ((w * h + h * d + w * d) / 3)) / (gap * gap));
    for (let i = 0; i < many; i++) {
      const y = 1 - (2 * (i + 0.5)) / many;
      const r = Math.sqrt(1 - y * y);
      const a = i * 2.399963;
      const [x, z] = [r * Math.cos(a), r * Math.sin(a)];
      put((x * w) / 2, (y * h) / 2, (z * d) / 2, [x, y, z]);
    }
  } else if (shape === 'cylinder' || shape === 'cone') {
    const rows = steps(h);
    const lean = shape === 'cone' ? Math.atan2(w / 2, h) : 0;
    for (let j = 0; j <= rows; j++) {
      const k = shape === 'cone' ? 1 - j / rows : 1;
      const many = Math.max(1, steps(TAU * (w / 2) * k));
      for (let i = 0; i < many; i++) {
        const a = (TAU * (i + (j % 2) / 2)) / many;
        put(
          (w / 2) * k * Math.cos(a),
          (j / rows - 0.5) * h,
          (d / 2) * k * Math.sin(a),
          [Math.cos(a) * Math.cos(lean), Math.sin(lean), Math.sin(a) * Math.cos(lean)],
          j === 0 || (j === rows && shape === 'cylinder') ? 1.22 : 1,
        );
      }
    }
    disc(-h / 2, w / 2, d / 2, -1);
    if (shape === 'cylinder') disc(h / 2, w / 2, d / 2, 1);
  } else if (shape === 'pyramid') {
    for (let side = 0; side < 4; side++) {
      const turn = (side * TAU) / 4;
      const [half, deep] = side % 2 === 0 ? [w / 2, d / 2] : [d / 2, w / 2];
      const long = Math.hypot(h, deep);
      const rows = steps(long);
      const n: V = [Math.sin(turn) * (h / long), deep / long, Math.cos(turn) * (h / long)];
      for (let j = 0; j <= rows; j++) {
        const k = 1 - j / rows;
        const many = steps(2 * half * k);
        for (let i = 0; i <= many; i++) {
          const [u, z] = [(many === 0 ? 0 : (i / many) * 2 - 1) * half * k, deep * k];
          put(
            u * Math.cos(turn) + z * Math.sin(turn),
            (j / rows - 0.5) * h,
            -u * Math.sin(turn) + z * Math.cos(turn),
            n,
            i === 0 || i === many || j === 0 ? 1.22 : 1,
          );
        }
      }
    }
  } else {
    // A ring lying flat: `h` is how thick it is.
    const [R, r] = [(w - h) / 2, h / 2];
    const around = steps(TAU * R);
    const tube = steps(TAU * r);
    for (let i = 0; i < around; i++)
      for (let j = 0; j < tube; j++) {
        const [a, b] = [(TAU * i) / around, (TAU * (j + (i % 2) / 2)) / tube];
        put((R + r * Math.cos(b)) * Math.cos(a), r * Math.sin(b), (R + r * Math.cos(b)) * Math.sin(a), [
          Math.cos(b) * Math.cos(a),
          Math.sin(b),
          Math.cos(b) * Math.sin(a),
        ]);
      }
  }
  return out;
}
