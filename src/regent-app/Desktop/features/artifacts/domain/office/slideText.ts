// The words of a slide. How big and where they are is said in up to six places,
// from the whole deck down to the single word; the last one to say it counts.
import { type Paint, colorIn } from './color';
import { counted, sign } from './wordLists';
import { type XmlNode, at, deep, every, isOn, num } from './xml';

export interface Run {
  readonly text: string;
  readonly css: Readonly<Record<string, string | number>>;
  readonly href?: string;
}
export interface Line {
  readonly css: Readonly<Record<string, string | number>>;
  /** Of the biggest word, in px: an empty line is as tall as its words would be. */
  readonly size: number;
  readonly mark?: { readonly text: string; readonly css: Readonly<Record<string, string | number>>; readonly room: number };
  readonly runs: readonly Run[];
}
export interface Body {
  readonly css: Readonly<Record<string, string | number>>;
  readonly stands: 'start' | 'center' | 'end';
  readonly turned?: string;
  readonly lines: readonly Line[];
}

const px = (emu: string | undefined, otherwise = 0) => num(emu, otherwise) / 9525;
const ALIGN: Record<string, string> = { ctr: 'center', r: 'right', just: 'justify', l: 'left' };

/** The last of `places` that says it. */
const last = <T>(places: readonly (XmlNode | undefined)[], ask: (node: XmlNode) => T | undefined): T | undefined => {
  for (let i = places.length - 1; i >= 0; i--) {
    const said = places[i] === undefined ? undefined : ask(places[i]!);
    if (said !== undefined) return said;
  }
  return undefined;
};

export function runCss(places: readonly (XmlNode | undefined)[], paint: Paint, scale: number): Record<string, string | number> {
  const say = (name: string) => last(places, (node) => node.attrs[name]);
  const color = last(places, (node) =>
    colorIn(at(node, 'solidFill') ?? every(at(node, 'gradFill/gsLst'), 'gs')[0], paint.theme, paint.names),
  );
  const face = last(places, (node) => at(node, 'latin')?.attrs.typeface);
  const font = face?.startsWith('+') ? paint.fonts[face.startsWith('+mj') ? 'major' : 'minor'] : face;
  const [under, strike, shift, wide] = [say('u'), say('strike'), num(say('baseline')), num(say('spc'))];
  const lines = [under !== undefined && under !== 'none' && 'underline', strike !== undefined && strike !== 'noStrike' && 'line-through']
    .filter(Boolean)
    .join(' ');
  const flag = (value: string | undefined) => value === '1' || value === 'true';
  return {
    // Hundredths of a point.
    fontSize: `${((num(say('sz'), 1800) / 75) * scale * (shift === 0 ? 1 : 0.66)).toFixed(2)}px`,
    ...(color === undefined ? {} : { color }),
    ...(font ? { fontFamily: `"${font.replace(/["\\]/g, '')}", sans-serif` } : {}),
    ...(flag(say('b')) ? { fontWeight: 700 } : {}),
    ...(flag(say('i')) ? { fontStyle: 'italic' } : {}),
    ...(lines === '' ? {} : { textDecoration: lines }),
    ...(say('cap') === 'all' ? { textTransform: 'uppercase' } : {}),
    ...(wide === 0 ? {} : { letterSpacing: `${(wide / 75).toFixed(2)}px` }),
    ...(shift === 0 ? {} : { verticalAlign: shift > 0 ? 'super' : 'sub' }),
  };
}

/** `styles`: the lists of level looks above this text, the farthest first. `bodies`: the same for the box. `base`:
 * what the shape or table says for all its words. */
export function bodyOf(
  node: XmlNode | undefined,
  styles: readonly (XmlNode | undefined)[],
  bodies: readonly (XmlNode | undefined)[],
  paint: Paint,
  base?: XmlNode,
): Body | undefined {
  if (node === undefined || deep(node, 't').every((t) => t.text === '')) return undefined;
  const boxes = [...bodies, at(node, 'bodyPr')];
  const box = (name: string) => last(boxes, (one) => one.attrs[name]);
  const fit = last(boxes, (one) => at(one, 'normAutofit') ?? at(one, 'noAutofit') ?? at(one, 'spAutoFit'));
  const scale = num(fit?.attrs.fontScale, 100_000) / 100_000;
  const tighter = num(fit?.attrs.lnSpcReduction) / 100_000;
  const counts: number[] = [];
  const lines = every(node, 'p').map((p): Line => {
    const own = at(p, 'pPr');
    const depth = num(own?.attrs.lvl);
    const levels = [...styles, at(node, 'lstStyle')].map((list) => at(list, `lvl${depth + 1}pPr`));
    const places = [...levels, own];
    const said = levels.map((level) => at(level, 'defRPr'));
    const looks = [...said.slice(0, -1), base, said.at(-1)];
    const say = (name: string) => last(places, (one) => one.attrs[name]);
    const runs: Run[] = p.kids.flatMap((kid): Run[] => {
      if (kid.name === 'br') return [{ text: '\n', css: runCss([...looks, at(kid, 'rPr')], paint, scale) }];
      if (kid.name !== 'r' && kid.name !== 'fld') return [];
      const href = paint.href(at(kid, 'rPr/hlinkClick')?.attrs['r:id'] ?? '');
      return [
        { text: at(kid, 't')?.text ?? '', css: runCss([...looks, at(kid, 'rPr')], paint, scale), ...(href === undefined ? {} : { href }) },
      ];
    });
    const gap = (name: string, size: number) => {
      const said = last(places, (one) => at(one, name));
      const points = at(said, 'spcPts');
      return points === undefined ? (num(at(said, 'spcPct')?.attrs.val) / 100_000) * size * 1.2 : num(points.attrs.val) / 75;
    };
    const size =
      Math.max(0, ...runs.map((run) => Number.parseFloat(String(run.css.fontSize)))) ||
      Number.parseFloat(String(runCss([...looks, at(p, 'endParaRPr')], paint, scale).fontSize));
    const spacing = last(places, (one) => at(one, 'lnSpc'));
    const exact = at(spacing, 'spcPts')?.attrs.val;
    const [left, first] = [px(say('marL')), px(say('indent'))];
    const bullet = last(places, (one) => one.kids.find((kid) => ['buNone', 'buChar', 'buAutoNum'].includes(kid.name)));
    counts.length = Math.min(counts.length, depth + 1);
    let text: string | undefined;
    if (runs.length > 0 && bullet?.name === 'buChar') text = sign(bullet.attrs.char ?? '•');
    if (runs.length > 0 && bullet?.name === 'buAutoNum') {
      counts[depth] = (counts[depth] ?? num(bullet.attrs.startAt, 1) - 1) + 1;
      const kind = bullet.attrs.type ?? 'arabicPeriod';
      const count = counted(
        counts[depth]!,
        /^alpha/.test(kind)
          ? kind.includes('Uc')
            ? 'upperLetter'
            : 'lowerLetter'
          : /^roman/.test(kind)
            ? kind.includes('Uc')
              ? 'upperRoman'
              : 'lowerRoman'
            : 'decimal',
      );
      text = kind.endsWith('ParenBoth')
        ? `(${count})`
        : kind.endsWith('ParenR')
          ? `${count})`
          : kind.endsWith('Plain')
            ? count
            : `${count}.`;
    } else if (bullet?.name !== 'buAutoNum') counts.length = Math.min(counts.length, depth);
    const tint = last(places, (one) => colorIn(at(one, 'buClr'), paint.theme, paint.names));
    const share = num(last(places, (one) => at(one, 'buSzPct'))?.attrs.val, 100_000) / 100_000;
    const { fontFamily: _, textDecoration: __, letterSpacing: ___, ...beside } = runs[0]?.css ?? {};
    return {
      size,
      css: {
        textAlign: ALIGN[say('algn') ?? 'l'] ?? 'left',
        paddingInlineStart: `${left}px`,
        textIndent: `${first}px`,
        marginTop: `${gap('spcBef', size)}px`,
        marginBottom: `${gap('spcAft', size)}px`,
        lineHeight:
          exact === undefined
            ? ((num(at(spacing, 'spcPct')?.attrs.val, 100_000) / 100_000 - tighter) * 1.2).toFixed(3)
            : `${num(exact) / 75}px`,
        ...(isOn(own) && say('rtl') === '1' ? { direction: 'rtl' } : {}),
      },
      ...(text === undefined
        ? {}
        : {
            mark: {
              text,
              room: Math.max(0, -first),
              css: { ...beside, fontSize: `${(size * share).toFixed(2)}px`, ...(tint === undefined ? {} : { color: tint }) },
            },
          }),
      runs,
    };
  });
  const stands = ({ ctr: 'center', b: 'end' } as const)[box('anchor') as 'ctr' | 'b'] ?? 'start';
  const turned = box('vert');
  return {
    stands,
    css: {
      padding: `${px(box('tIns'), 45_720)}px ${px(box('rIns'), 91_440)}px ${px(box('bIns'), 45_720)}px ${px(box('lIns'), 91_440)}px`,
      whiteSpace: box('wrap') === 'none' ? 'pre' : 'pre-wrap',
    },
    ...(turned === undefined || turned === 'horz' ? {} : { turned }),
    lines,
  };
}
