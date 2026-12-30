// The earth, its land in dots, with places and the ways between them.
import { LAND } from './land';
import { type Dot, scene, type Scene, type V, type Word } from './scene';
import { solid } from './solid';

const TAU = 2 * Math.PI;

const onEarth = (lat: number, lon: number, r = 1): V => {
  const [a, b] = [(lat * Math.PI) / 180, (lon * Math.PI) / 180];
  return [r * Math.cos(a) * Math.sin(b), r * Math.sin(a), r * Math.cos(a) * Math.cos(b)];
};

/** The earth, its land in dots, with places and the ways between them. */
export function globe({
  places,
  ways = [],
}: {
  places: readonly { name: string; lat: number; lon: number }[];
  ways?: readonly (readonly [number, number])[];
}): Scene {
  const bits = atob(LAND);
  const land = (lat: number, lon: number) => {
    const [j, i] = [Math.min(89, Math.floor((90 - lat) / 2)), Math.floor(((((lon + 180) % 360) + 360) % 360) / 2)];
    const k = j * 180 + i;
    return (bits.charCodeAt(k >> 3) >> (7 - (k & 7))) & 1;
  };
  const R = 0.96;
  const dots: Dot[] = [];
  for (let lat = -88; lat <= 88; lat += 2.35) {
    const many = Math.max(4, Math.round((360 / 2.35) * Math.cos((lat * Math.PI) / 180)));
    for (let i = 0; i < many; i++) {
      const lon = (360 * i) / many - 180;
      const on = land(lat, lon) === 1;
      if (on || i % 2 === 0) dots.push({ at: onEarth(lat, lon, R), n: onEarth(lat, lon), s: on ? 1.15 : 0.32, tone: 'ink' });
    }
  }
  for (const [a, b] of ways) {
    const [p, q] = [places[a], places[b]];
    if (p === undefined || q === undefined) continue;
    const [u, v] = [onEarth(p.lat, p.lon), onEarth(q.lat, q.lon)];
    const turn = Math.acos(Math.min(1, Math.max(-1, u[0] * v[0] + u[1] * v[1] + u[2] * v[2])));
    const many = Math.max(8, Math.round(turn / 0.052));
    for (let i = 0; i <= many; i++) {
      const [k, j] = [Math.sin((1 - i / many) * turn) / Math.sin(turn), Math.sin((i / many) * turn) / Math.sin(turn)];
      const lift = R * (1.015 + 0.24 * Math.min(1, turn / 1.4) * Math.sin((Math.PI * i) / many));
      const n: V = [u[0] * k + v[0] * j, u[1] * k + v[1] * j, u[2] * k + v[2] * j];
      dots.push({ at: [n[0] * lift, n[1] * lift, n[2] * lift], s: 0.86, tone: 'sea', part: -1 });
    }
  }
  const words: Word[] = [];
  places.forEach((p) => {
    dots.push({ at: onEarth(p.lat, p.lon, R * 1.01), n: onEarth(p.lat, p.lon), s: 2.3, tone: 'sea', even: true });
    words.push({ at: onEarth(p.lat + 7, p.lon, R * 1.02), n: onEarth(p.lat, p.lon), text: p.name, weight: 660 });
  });
  const mean = places.reduce((a, p) => [a[0] + onEarth(p.lat, p.lon)[0], a[1] + onEarth(p.lat, p.lon)[1], a[2] + onEarth(p.lat, p.lon)[2]] as V, [
    0, 0, 0,
  ] as V);
  return scene({
    dots,
    words,
    solids: [{ part: -2, hit: solid({ shape: 'ball', size: [2 * R * 0.985, 2 * R * 0.985, 2 * R * 0.985] }) }],
    yaw: -Math.atan2(mean[0], mean[2] || 1e-6),
    pitch: Math.max(-0.6, Math.min(0.6, Math.atan2(mean[1], Math.hypot(mean[0], mean[2]) || 1))),
  });
}
