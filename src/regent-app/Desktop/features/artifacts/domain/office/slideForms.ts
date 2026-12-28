// The outlines of PowerPoint's shapes, in px: the common ones by name, and the
// ones somebody drew by hand. A name that isn't here is drawn as its box.
import { type XmlNode, at, every, num } from './xml';

export type Form =
  | { readonly kind: 'box'; /** Of the corners. */ readonly radius: number }
  | { readonly kind: 'oval' }
  | { readonly kind: 'path'; readonly d: string; /** A line: nothing to fill. */ readonly open?: boolean };

type Point = readonly [number, number];
const n = (v: number) => Number(v.toFixed(2));
const through = (points: readonly Point[]) => `M${points.map(([x, y]) => `${n(x)} ${n(y)}`).join('L')}Z`;

/** A star of `tips`, or a regular shape when `inner` is 1 and every other corner lies on the line. */
function star(tips: number, inner: number, w: number, h: number): Point[] {
  return Array.from({ length: tips * 2 }, (_, i) => {
    const [turn, reach] = [(Math.PI * i) / tips - Math.PI / 2, i % 2 === 0 ? 0.5 : inner / 2];
    return [w * (0.5 + reach * Math.cos(turn)), h * (0.5 + reach * Math.sin(turn))];
  });
}
/** Drawn the other way round it cuts a hole. */
const oval = (cx: number, cy: number, rx: number, ry: number, way = 0) =>
  `M${n(cx - rx)} ${n(cy)}a${n(rx)} ${n(ry)} 0 1 ${way} ${n(2 * rx)} 0a${n(rx)} ${n(ry)} 0 1 ${way} ${n(-2 * rx)} 0Z`;

function named(name: string, w: number, h: number, adjust: (i: number, usual: number) => number): Form {
  const small = Math.min(w, h);
  const poly = (...points: Point[]): Form => ({ kind: 'path', d: through(points) });
  const cut = small * adjust(0, 0.25);
  // Arrows are drawn to the right and turned: along, across, and the head's length.
  const arrow = (long: number, wide: number): Point[] => {
    const [neck, head] = [long - small * adjust(1, 0.5), (wide * (1 - adjust(0, 0.5))) / 2];
    return [
      [0, head],
      [neck, head],
      [neck, 0],
      [long, wide / 2],
      [neck, wide],
      [neck, wide - head],
      [0, wide - head],
    ];
  };
  switch (name) {
    case 'roundRect':
    case 'flowChartAlternateProcess':
      return { kind: 'box', radius: small * adjust(0, 0.16667) };
    case 'round2SameRect':
    case 'round1Rect':
    case 'snipRoundRect':
      return { kind: 'box', radius: small * 0.1 };
    case 'ellipse':
    case 'flowChartConnector':
      return { kind: 'oval' };
    case 'triangle':
    case 'flowChartExtract':
      return poly([w * adjust(0, 0.5), 0], [w, h], [0, h]);
    case 'rtTriangle':
      return poly([0, 0], [w, h], [0, h]);
    case 'diamond':
    case 'flowChartDecision':
      return poly([w / 2, 0], [w, h / 2], [w / 2, h], [0, h / 2]);
    case 'parallelogram':
    case 'flowChartInputOutput':
      return poly([cut, 0], [w, 0], [w - cut, h], [0, h]);
    case 'trapezoid':
      return poly([cut, 0], [w - cut, 0], [w, h], [0, h]);
    case 'pentagon':
      return { kind: 'path', d: through(star(5, 0.809, w, h)) };
    case 'hexagon':
      return poly([cut, 0], [w - cut, 0], [w, h / 2], [w - cut, h], [cut, h], [0, h / 2]);
    case 'octagon': {
      const c = small * adjust(0, 0.29289);
      return poly([c, 0], [w - c, 0], [w, c], [w, h - c], [w - c, h], [c, h], [0, h - c], [0, c]);
    }
    case 'star4':
      return { kind: 'path', d: through(star(4, 0.38, w, h)) };
    case 'star5':
      return { kind: 'path', d: through(star(5, 0.382, w, h)) };
    case 'star6':
      return { kind: 'path', d: through(star(6, 0.577, w, h)) };
    case 'star8':
      return { kind: 'path', d: through(star(8, 0.75, w, h)) };
    case 'plus':
    case 'mathPlus': {
      const c = name === 'plus' ? small * adjust(0, 0.25) : small * 0.38;
      return poly(
        [c, 0],
        [w - c, 0],
        [w - c, c],
        [w, c],
        [w, h - c],
        [w - c, h - c],
        [w - c, h],
        [c, h],
        [c, h - c],
        [0, h - c],
        [0, c],
        [c, c],
      );
    }
    case 'chevron':
      return poly(
        [0, 0],
        [w - small * adjust(0, 0.5), 0],
        [w, h / 2],
        [w - small * adjust(0, 0.5), h],
        [0, h],
        [small * adjust(0, 0.5), h / 2],
      );
    case 'homePlate':
      return poly([0, 0], [w - small * adjust(0, 0.5), 0], [w, h / 2], [w - small * adjust(0, 0.5), h], [0, h]);
    case 'rightArrow':
      return poly(...arrow(w, h));
    case 'leftArrow':
      return poly(...arrow(w, h).map(([x, y]): Point => [w - x, y]));
    case 'downArrow':
      return poly(...arrow(h, w).map(([x, y]): Point => [y, x]));
    case 'upArrow':
      return poly(...arrow(h, w).map(([x, y]): Point => [y, h - x]));
    case 'donut':
      return { kind: 'path', d: oval(w / 2, h / 2, w / 2, h / 2) + oval(w / 2, h / 2, w / 2 - cut, h / 2 - cut, 1) };
    case 'heart':
      return {
        kind: 'path',
        d: `M${n(w / 2)} ${n(h / 4)}C${n(w * 0.71)} ${n(-h / 3)} ${n(w * 1.52)} ${n(h / 4)} ${n(w / 2)} ${n(h)}C${n(-w * 0.52)} ${n(h / 4)} ${n(w * 0.29)} ${n(-h / 3)} ${n(w / 2)} ${n(h / 4)}Z`,
      };
    case 'cloud':
      return {
        kind: 'path',
        d: (
          [
            [0.28, 0.42, 0.2, 0.26],
            [0.52, 0.3, 0.22, 0.28],
            [0.76, 0.42, 0.19, 0.25],
            [0.84, 0.62, 0.16, 0.2],
            [0.6, 0.7, 0.24, 0.28],
            [0.32, 0.72, 0.2, 0.24],
            [0.16, 0.6, 0.16, 0.2],
            [0.5, 0.52, 0.3, 0.3],
          ] as const
        )
          .map(([x, y, rx, ry]) => oval(x * w, y * h, rx * w, ry * h))
          .join(''),
      };
    case 'wedgeRectCallout':
    case 'wedgeRoundRectCallout':
    case 'wedgeEllipseCallout': {
      const tip: Point = [w * (0.5 + adjust(0, -0.20833)), h * (0.5 + adjust(1, 0.625))];
      const [foot, edge] = [w * (tip[0] < w / 2 ? 0.17 : 0.58), tip[1] < h / 2 ? 0 : h];
      const round = name === 'wedgeEllipseCallout';
      const tail: Point[] = [[foot, round ? h / 2 : edge], tip, [foot + w * 0.25, round ? h / 2 : edge]];
      return {
        kind: 'path',
        d:
          (round
            ? oval(w / 2, h / 2, w / 2, h / 2)
            : through([
                [0, 0],
                [w, 0],
                [w, h],
                [0, h],
              ])) + through(tip[1] < h / 2 ? tail.reverse() : tail),
      };
    }
    case 'pie':
    case 'arc':
    case 'chord': {
      const [from, to] = [adjust(0, name === 'arc' ? 162 : 0) / 0.6, adjust(1, name === 'arc' ? 0 : 162) / 0.6].map(
        (turn) => (turn * Math.PI) / 180,
      ) as [number, number];
      const spot = (turn: number) => `${n(w / 2 + (w / 2) * Math.cos(turn))} ${n(h / 2 + (h / 2) * Math.sin(turn))}`;
      const far = (to - from + 2 * Math.PI) % (2 * Math.PI) > Math.PI ? 1 : 0;
      const bow = `${spot(from)}A${n(w / 2)} ${n(h / 2)} 0 ${far} 1 ${spot(to)}`;
      return name === 'arc'
        ? { kind: 'path', d: `M${bow}`, open: true }
        : { kind: 'path', d: name === 'pie' ? `M${n(w / 2)} ${n(h / 2)}L${bow}Z` : `M${bow}Z` };
    }
    case 'line':
    case 'straightConnector1':
      return { kind: 'path', d: `M0 0L${n(w)} ${n(h)}`, open: true };
    case 'bentConnector2':
    case 'bentConnector3':
      return { kind: 'path', d: `M0 0H${n(w / 2)}V${n(h)}H${n(w)}`, open: true };
    case 'curvedConnector3':
      return { kind: 'path', d: `M0 0C${n(w / 2)} 0 ${n(w / 2)} ${n(h)} ${n(w)} ${n(h)}`, open: true };
    default:
      return { kind: 'box', radius: 0 };
  }
}

/** A shape somebody drew: its own moves, in a space of its own size. */
function drawn(node: XmlNode, w: number, h: number): Form {
  const d = every(at(node, 'pathLst'), 'path')
    .map((path) => {
      const [sx, sy] = [w / (num(path.attrs.w) || w || 1), h / (num(path.attrs.h) || h || 1)];
      return path.kids
        .map((step) => {
          const points = every(step, 'pt')
            .map(({ attrs }) => `${n(num(attrs.x) * sx)} ${n(num(attrs.y) * sy)}`)
            .join(' ');
          return (
            { moveTo: `M${points}`, lnTo: `L${points}`, cubicBezTo: `C${points}`, quadBezTo: `Q${points}`, close: 'Z' }[step.name] ?? ''
          );
        })
        .join('');
    })
    .join('');
  return { kind: 'path', d };
}

export function formOf(spPr: XmlNode | undefined, w: number, h: number): Form {
  const own = at(spPr, 'custGeom');
  if (own !== undefined) return drawn(own, w, h);
  const preset = at(spPr, 'prstGeom');
  // Angles count 60000 to a degree, everything else 100000 to the whole.
  const guides = every(at(preset, 'avLst'), 'gd').map((gd) => num(gd.attrs.fmla?.replace(/^val\s+/, '')) / 100_000);
  return named(preset?.attrs.prst ?? 'rect', w, h, (i, usual) => guides[i] ?? usual);
}
