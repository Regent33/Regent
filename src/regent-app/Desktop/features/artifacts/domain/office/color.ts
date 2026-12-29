// The colours of Office files: names from the theme, made lighter or darker.
import { type XmlNode, at, every, num } from './xml';

/** `accent1` and its like, as `RRGGBB`. */
export type Theme = Readonly<Record<string, string>>;

const NAMED: Record<string, string> = {
  black: '000000',
  white: 'FFFFFF',
  red: 'FF0000',
  green: '008000',
  blue: '0000FF',
  yellow: 'FFFF00',
  gray: '808080',
  grey: '808080',
  orange: 'FFA500',
  purple: '800080',
};
const OFFICE: Theme = {
  dk1: '000000',
  lt1: 'FFFFFF',
  dk2: '1F497D',
  lt2: 'EEECE1',
  accent1: '4F81BD',
  accent2: 'C0504D',
  accent3: '9BBB59',
  accent4: '8064A2',
  accent5: '4BACC6',
  accent6: 'F79646',
  hlink: '0563C1',
  folHlink: '954F72',
};
const SAME: Record<string, string> = { tx1: 'dk1', bg1: 'lt1', tx2: 'dk2', bg2: 'lt2' };

export function themeOf(root: XmlNode | undefined): Theme {
  const scheme = at(root, 'theme/themeElements/clrScheme');
  const own = Object.fromEntries((scheme?.kids ?? []).map((one) => [one.name, one.kids[0]?.attrs.lastClr ?? one.kids[0]?.attrs.val ?? '']));
  return { ...OFFICE, ...own };
}

const parts = (hex: string) => [0, 2, 4].map((i) => Number.parseInt(hex.slice(i, i + 2), 16) / 255);
const hex = (rgb: readonly number[]) =>
  rgb
    .map((c) =>
      Math.round(Math.min(1, Math.max(0, c)) * 255)
        .toString(16)
        .padStart(2, '0'),
    )
    .join('')
    .toUpperCase();
export const isHex = (text: string | undefined): text is string => /^[0-9a-f]{6}$/i.test(text ?? '');

/** The colour with its lightness changed by `change`, as Office counts it (HSL). */
export function relight(color: string, change: (light: number) => number): string {
  const [r, g, b] = parts(color) as [number, number, number];
  const [max, min] = [Math.max(r, g, b), Math.min(r, g, b)];
  const light = (max + min) / 2;
  const to = Math.min(1, Math.max(0, change(light)));
  const spread = max - min;
  if (spread === 0) return hex([to, to, to]);
  const full = spread / (1 - Math.abs(2 * light - 1));
  const chroma = full * (1 - Math.abs(2 * to - 1));
  return hex([r, g, b].map((c) => ((c - light) / spread) * chroma + to));
}

/** What Excel's `tint` does: below zero darker, above it lighter. */
export const tinted = (color: string, tint: number) =>
  tint === 0 ? color : relight(color, (l) => (tint < 0 ? l * (1 + tint) : l * (1 - tint) + tint));

/** The colour inside a fill, a line or a run, as CSS. `names` is the master's own
 * wording (`bg1` is `lt1`), `self` stands for the shape's own colour (`phClr`). */
export function colorIn(
  node: XmlNode | undefined,
  theme: Theme,
  names: Readonly<Record<string, string>> = {},
  self?: string,
): string | undefined {
  const own = node?.kids.find((kid) => kid.name.endsWith('Clr'));
  if (own === undefined) return undefined;
  const name = own.attrs.val ?? '';
  let color =
    own.name === 'sysClr'
      ? (own.attrs.lastClr ?? '000000')
      : own.name === 'schemeClr'
        ? name === 'phClr'
          ? self
          : theme[names[name] ?? SAME[name] ?? name]
        : (NAMED[name] ?? name);
  if (!isHex(color)) return undefined;
  let alpha = 1;
  for (const change of own.kids) {
    const by = num(change.attrs.val) / 100_000;
    if (change.name === 'alpha') alpha = by;
    else if (change.name === 'lumMod') color = relight(color, (l) => l * by);
    else if (change.name === 'lumOff') color = relight(color, (l) => l + by);
    else if (change.name === 'shade') color = hex(parts(color).map((c) => c * by));
    else if (change.name === 'tint') color = hex(parts(color).map((c) => c * by + 1 - by));
  }
  return alpha < 1
    ? `#${color}${Math.round(Math.max(0, alpha) * 255)
        .toString(16)
        .padStart(2, '0')}`
    : `#${color}`;
}

/** What a slide's readers share: colours, their names on this master, fonts. */
export interface Paint {
  readonly theme: Theme;
  readonly names: Readonly<Record<string, string>>;
  readonly fonts: Readonly<Record<string, string>>;
  readonly href: (id: string) => string | undefined;
}

/** A fill as a CSS background. `undefined` says nothing, `none` says it is empty. */
export function fillOf(
  node: XmlNode | undefined,
  paint: Paint,
  picture?: (id: string) => string | undefined,
  self?: string,
): string | undefined {
  if (at(node, 'noFill') !== undefined) return 'none';
  const plain = colorIn(at(node, 'solidFill'), paint.theme, paint.names, self);
  if (plain !== undefined) return plain;
  const blend = at(node, 'gradFill');
  if (blend !== undefined) {
    const stops = every(at(blend, 'gsLst'), 'gs')
      .map((gs) => [colorIn(gs, paint.theme, paint.names, self) ?? '#000000', num(gs.attrs.pos) / 1000] as const)
      .sort((a, b) => a[1] - b[1]);
    const list = stops.map(([color, pos]) => `${color} ${pos}%`).join(', ');
    return at(blend, 'path') === undefined
      ? `linear-gradient(${num(at(blend, 'lin')?.attrs.ang) / 60_000 + 90}deg, ${list})`
      : `radial-gradient(circle, ${list})`;
  }
  const url = picture?.(at(node, 'blipFill/blip')?.attrs['r:embed'] ?? '');
  return url === undefined ? undefined : `url("${url}") center / 100% 100%`;
}
