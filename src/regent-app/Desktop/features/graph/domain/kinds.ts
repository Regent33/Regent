// A colour and a glyph for each kind of memory. The colours are the App's own
// (the agents' set in shared/ui/shades), deepened for the light theme and
// lifted a little for the dark one, so a dot is at least 3:1 on the page in
// both. The glyph says the same thing without colour.
import { COLORS } from '@/shared/ui/shades/characters';

/** The colour, then how much black it takes to read on the light page. */
const HUES = {
  teal: [COLORS.teal, 0.14],
  sun: [COLORS.sun, 0.3],
  sky: [COLORS.sky, 0.2],
  coral: [COLORS.coral, 0.2],
  lime: [COLORS.lime, 0.3],
  pink: [COLORS.pink, 0.2],
  silver: [COLORS.silver, 0.3],
} as const satisfies Record<string, readonly [string, number]>;

const KNOWN: Record<string, { hue: keyof typeof HUES; glyph: string }> = {
  memory: { hue: 'teal', glyph: '✦' },
  user: { hue: 'sun', glyph: '★' },
  episode: { hue: 'sky', glyph: '❝' },
  entity: { hue: 'coral', glyph: '◆' },
  fact: { hue: 'lime', glyph: '●' },
  goal: { hue: 'pink', glyph: '⚑' },
  preference: { hue: 'silver', glyph: '♥' },
  habit: { hue: 'teal', glyph: '↻' },
  constraint: { hue: 'coral', glyph: '!' },
  page: { hue: 'sky', glyph: '¶' },
};
/** For kinds this page has not met, so a new one needs no code change. */
const SPARE = ['lime', 'pink', 'silver', 'coral'] as const;

/** Mix a #rrggbb colour toward white (255) or black (0). */
function mix(hex: string, amount: number, toward: number): string {
  const n = Number.parseInt(hex.slice(1), 16);
  const channel = (c: number) => Math.round(c + (toward - c) * amount).toString(16).padStart(2, '0');
  return `#${channel(n >> 16)}${channel((n >> 8) & 255)}${channel(n & 255)}`;
}

export function kindColor(kind: string, dark: boolean): string {
  let h = 5381;
  for (let i = 0; i < kind.length; i++) h = ((h << 5) + h + kind.charCodeAt(i)) >>> 0;
  const [color, black] = HUES[KNOWN[kind]?.hue ?? SPARE[h % SPARE.length]];
  return dark ? mix(color, 0.12, 255) : mix(color, black, 0);
}

export function kindGlyph(kind: string): string {
  return KNOWN[kind]?.glyph ?? (kind.charAt(0).toUpperCase() || '?');
}
