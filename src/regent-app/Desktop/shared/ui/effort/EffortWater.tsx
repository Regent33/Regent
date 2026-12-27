'use client';
// What shoots along the effort line into the thumb: water, harder with every
// level (drawWater), from XHigh a beam of energy, at Max a golden one with
// lightning (drawBeam), and at Ultra calm silver strands (drawStrands). Its
// power is the thumb's own place, read every frame, so it follows a drag and the
// thumb's settling alike. It runs only while the card is open; with reduced
// motion it is a still picture. Place and colors: app/effort.css.
import { type RefObject, useEffect, useRef } from 'react';
import { drawAura, drawBeam, drawFront, drawLightning, drawSparks, goldAt, golden } from './drawBeam';
import { drawCalm, drawStrands, silverAt, silvery } from './drawStrands';
import { type Colors, COLORS, drawDrops, drawFoam, drawJet, MID } from './drawWater';
import { placeOf, powerOf } from './levels';
import { type Drop, splash } from './water';

/** Room for the splash over the row, and for the glow beside it, as in the CSS. */
const ABOVE = 36;
const BESIDE = 16;
/** Past High, on the way to XHigh, the water catches light. From there to Max
 * the beam still grows, and gold runs along it from the left into the thumb. */
const IGNITES = powerOf('high') + 0.07;
const WHOLE = powerOf('xhigh') - 0.02;
const AT_MAX = 1.25;

export function EffortWater({ thumb }: { thumb: RefObject<HTMLElement | null> }) {
  const canvas = useRef<HTMLCanvasElement>(null);

  useEffect(() => {
    const el = canvas.current;
    const pen = el?.getContext('2d');
    if (!el || !pen) return;
    const still = matchMedia('(prefers-reduced-motion: reduce)').matches;
    const style = getComputedStyle(el);
    let drops: readonly Drop[] = [];
    let was = { t: performance.now(), x: Number.NaN };
    let frame = 0;
    const draw = (now: number) => {
      frame = requestAnimationFrame(draw);
      const head = thumb.current;
      const row = head?.parentElement;
      if (!head || !row) return;
      const x = head.offsetLeft;
      if (still && x === was.x) return;
      const dt = Math.min(0.05, (now - was.t) / 1000);
      const place = x / (row.clientWidth - head.offsetWidth);
      const jet = { from: head.offsetWidth / 2, to: x, power: Math.min(1, place / placeOf('max')) };
      const silver = silverAt(place);
      // Ultra is calm: hardly a spark leaves the thumb.
      const spray = jet.power * (1 - 0.7 * silver);
      const hit = { x: x + 4, y: MID };
      if (still) {
        drops = [];
        for (let i = 0; i < 40; i++) drops = splash(drops, hit, spray, 0, 1 / 60);
      } else {
        drops = splash(drops, hit, spray, (x - was.x || 0) / (dt || 1), dt);
      }
      was = { t: now, x };
      const t = still ? 0 : now / 1000;
      const colors = Object.fromEntries(COLORS.map((name) => [name, style.getPropertyValue(name)])) as Colors;
      const scale = devicePixelRatio;
      const [width, height] = [Math.round(el.clientWidth * scale), Math.round(el.clientHeight * scale)];
      if (el.width !== width || el.height !== height) Object.assign(el, { width, height });
      pen.setTransform(1, 0, 0, 1, 0, 0);
      pen.clearRect(0, 0, width, height);
      pen.setTransform(scale, 0, 0, scale, BESIDE * scale, ABOVE * scale);
      pen.lineCap = 'round';
      // Nothing until the thumb has left the tap.
      const lit = Math.min(1, Math.max(0, (jet.power - IGNITES) / (WHOLE - IGNITES)));
      const charge = lit + Math.max(0, (jet.power - WHOLE) / (1 - WHOLE)) * (AT_MAX - 1);
      if (jet.to > jet.from && charge < 1) {
        drawJet(pen, jet, t, colors);
        drawFoam(pen, jet, t, colors);
      }
      if (charge > 0) drawBeam(pen, jet, t, charge, colors);
      /** The next picture, over the last one as far as it has come. */
      const over = (come: number, look: Colors, picture: () => void) => {
        if (come <= 0) return;
        pen.save();
        pen.beginPath();
        // Whole, it takes in the burst at the thumb and its glow.
        pen.rect(-BESIDE, -ABOVE, BESIDE + jet.to * come + (come < 1 ? 0 : el.clientWidth), ABOVE + el.clientHeight);
        pen.clip();
        pen.clearRect(-BESIDE, -ABOVE, el.clientWidth, el.clientHeight);
        picture();
        pen.restore();
        if (come < 1) drawFront(pen, jet.to * come, t, look);
      };
      const middle = x + head.offsetWidth / 2;
      const gold = goldAt(jet.power);
      const max = golden(colors);
      const ultra = silvery(colors);
      over(gold, max, () => {
        if (gold === 1) drawAura(pen, middle, t, max);
        drawBeam(pen, jet, t, charge, max);
        drawLightning(pen, jet, t, max);
      });
      over(silver, ultra, () => {
        if (silver === 1) drawCalm(pen, middle, t, colors);
        // On their way they meet where the silver has come to.
        drawStrands(pen, { ...jet, to: jet.to * silver }, t, colors);
      });
      (charge > 0.5 ? drawSparks : drawDrops)(pen, drops, silver > 0.5 ? ultra : gold > 0.5 ? max : colors);
    };
    frame = requestAnimationFrame(draw);
    return () => cancelAnimationFrame(frame);
  }, [thumb]);

  return <canvas ref={canvas} aria-hidden className="effort-water" />;
}
