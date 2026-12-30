// A number as Excel would write it, from the cell's own format: `#,##0.00`,
// `0%`, `d mmm yyyy`, with a part for numbers below zero, zero and words.
export interface Shown {
  readonly text: string;
  readonly color?: string;
}
export type Value = number | string | boolean;

/** The formats a file only names by number. */
export const BUILT_IN: Readonly<Record<number, string>> = {
  1: '0',
  2: '0.00',
  3: '#,##0',
  4: '#,##0.00',
  9: '0%',
  10: '0.00%',
  11: '0.00E+00',
  14: 'dd/mm/yyyy',
  15: 'd-mmm-yy',
  16: 'd-mmm',
  17: 'mmm-yy',
  18: 'h:mm AM/PM',
  19: 'h:mm:ss AM/PM',
  20: 'h:mm',
  21: 'h:mm:ss',
  22: 'dd/mm/yyyy h:mm',
  37: '#,##0;(#,##0)',
  38: '#,##0;[Red](#,##0)',
  39: '#,##0.00;(#,##0.00)',
  40: '#,##0.00;[Red](#,##0.00)',
  45: 'mm:ss',
  46: '[h]:mm:ss',
  47: 'mm:ss.0',
  48: '##0.0E+0',
  49: '@',
};
const COLORS: Record<string, string> = {
  red: '#c00000',
  green: '#00803c',
  blue: '#0000ff',
  black: '#000000',
  white: '#ffffff',
  yellow: '#b58900',
  magenta: '#c000c0',
  cyan: '#008b8b',
};

/** Quoted words, `\x`, `_x` (a gap), `*x` (fills the cell), `[..]`, date letters, digits, anything else. */
const TOKEN =
  /"([^"]*)"|\\(.)|_(.)|\*.|\[([^\]]*)\]|(AM\/PM|A\/P|y+|m+|d+|h+|s+(?:\.0+)?)|([0#?][0#?,]*(?:\.[0#?]*)?,*|\.[0#?]+)|(E[+-]0+)|(@)|(General)|(.)/gi;

const general = (n: number): string => {
  if (n !== 0 && (Math.abs(n) >= 1e11 || Math.abs(n) < 1e-9))
    return n
      .toExponential(5)
      .replace(/\.?0+e/, 'E')
      .replace('e', 'E');
  return String(Number(n.toPrecision(10)));
};

function sections(code: string): string[] {
  const parts = [''];
  for (const [piece] of code.matchAll(/"[^"]*"|\\.|\[[^\]]*\]|[^]/g)) {
    if (piece === ';') parts.push('');
    else parts[parts.length - 1] += piece;
  }
  return parts;
}

/** Excel counts days from 1900 and believes that year had a 29th of February. */
export const dayOf = (serial: number, from1904 = false): Date =>
  new Date(Math.round((serial - (from1904 ? 24_107 : serial < 60 ? 25_568 : 25_569)) * 86_400_000));

function dated(value: number, code: string, lang: string, from1904: boolean): string {
  const day = dayOf(value, from1904);
  const name = (how: Intl.DateTimeFormatOptions) => day.toLocaleDateString(lang, { ...how, timeZone: 'UTC' });
  const two = (n: number, width = 2) => String(n).padStart(width, '0');
  const half = /AM\/PM|A\/P/i.test(code);
  const tokens = [...code.matchAll(TOKEN)];
  let last = '';
  return tokens
    .map((token, i) => {
      const [, quoted, escaped, gap, bracket, date] = token;
      if (quoted !== undefined || escaped !== undefined) return quoted ?? escaped;
      if (gap !== undefined) return ' ';
      if (bracket !== undefined) {
        last = bracket[0]?.toLowerCase() ?? '';
        return /^h+$/i.test(bracket) ? String(Math.floor(value * 24 + 1e-9)) : '';
      }
      if (date === undefined) return token[0].startsWith('*') ? '' : token[0];
      const [kind, width] = [date[0]!.toLowerCase(), date.length];
      if (/^A/i.test(date)) return day.getUTCHours() < 12 ? 'AM' : 'PM';
      // `m` is minutes beside hours or seconds, months elsewhere.
      const next = tokens.slice(i + 1).find((t) => t[5] !== undefined)?.[5];
      const minutes = kind === 'm' && (last === 'h' || /^s/i.test(next ?? ''));
      last = kind;
      if (kind === 'y') return width > 2 ? String(day.getUTCFullYear()) : two(day.getUTCFullYear() % 100);
      if (minutes) return two(day.getUTCMinutes(), Math.min(width, 2));
      if (kind === 'm') return width > 2 ? name({ month: width === 3 ? 'short' : 'long' }) : two(day.getUTCMonth() + 1, width);
      if (kind === 'd') return width > 2 ? name({ weekday: width === 3 ? 'short' : 'long' }) : two(day.getUTCDate(), width);
      if (kind === 'h') return two(half ? day.getUTCHours() % 12 || 12 : day.getUTCHours(), Math.min(width, 2));
      const seconds = day.getUTCSeconds() + (date.includes('.') ? day.getUTCMilliseconds() / 1000 : 0);
      return date.includes('.')
        ? seconds.toFixed(Math.min(3, date.length - date.indexOf('.') - 1)).padStart(date.length, '0')
        : two(seconds, Math.min(width, 2));
    })
    .join('');
}

function digits(value: number, pattern: string, scientific: string | undefined): string {
  // A comma at the end leaves out three places: millions as `0.0,,`.
  const thousands = /,+$/.exec(pattern)?.[0].length ?? 0;
  const [whole, part = ''] = pattern.replace(/,+$/, '').split('.') as [string, string?];
  const least = part.replace(/[^0]/g, '').length;
  const n = value / 1000 ** thousands;
  if (scientific !== undefined)
    return n
      .toExponential(Math.min(20, part.length))
      .replace(
        /e([+-])(\d+)/,
        (_, s: string, e: string) => `E${s === '-' || scientific[1] === '+' ? s : ''}${e.padStart(scientific.length - 2, '0')}`,
      );
  let [head, tail = ''] = n.toFixed(Math.min(20, part.length)).split('.') as [string, string?];
  while (tail.length > least && tail.endsWith('0')) tail = tail.slice(0, -1);
  head = head.padStart(whole.replace(/[^0]/g, '').length, '0');
  if (head === '0' && !whole.includes('0')) head = '';
  if (whole.includes(',')) head = head.replace(/\B(?=(\d{3})+$)/g, ',');
  return tail === '' ? head : `${head}.${tail}`;
}

export function shownAs(value: Value, code = 'General', lang = 'en', from1904 = false): Shown {
  const parts = sections(code);
  if (typeof value === 'boolean') return { text: value ? 'TRUE' : 'FALSE' };
  if (typeof value === 'string') {
    const words = parts[3] ?? (parts[0]!.includes('@') ? parts[0]! : '@');
    return {
      text: words.replace(TOKEN, (all, quoted, escaped, gap, bracket, _d, _n, _e, at) =>
        at ? value : (quoted ?? escaped ?? (gap !== undefined ? ' ' : bracket !== undefined ? '' : all)),
      ),
    };
  }
  const own = value < 0 ? parts[1] : value === 0 ? parts[2] : undefined;
  const section = own ?? parts[0]!;
  const color = COLORS[/\[(\w+)\]/.exec(section)?.[1]?.toLowerCase() ?? ''];
  const bare = section.replace(/"[^"]*"|\\.|_.|\*.|\[(?!h+\])[^\]]*\]/gi, '');
  const done = (text: string): Shown => (color === undefined ? { text } : { text, color });
  if (/general/i.test(bare) || section === '') return done(section === '' && own !== undefined ? '' : general(value));
  if (/[ymdhs]/i.test(bare.replace(/E[+-]/g, ''))) return done(dated(value, section, lang, from1904));
  const size = Math.abs(value) * 100 ** (bare.split('%').length - 1);
  const scientific = /E[+-]0+/i.exec(bare)?.[0];
  let written = false;
  const text = section.replace(TOKEN, (all, quoted, escaped, gap, bracket, _d, pattern, exponent, at) => {
    if (pattern !== undefined) {
      const first = !written;
      written = true;
      return first ? digits(size, pattern as string, scientific) : '';
    }
    if (at !== undefined) return general(size);
    if (bracket !== undefined) return /^\$([^-]*)/.exec(bracket as string)?.[1] ?? '';
    return exponent !== undefined || all.startsWith('*') ? '' : (quoted ?? escaped ?? (gap !== undefined ? ' ' : all));
  });
  return done(value < 0 && own === undefined ? `-${text}` : text);
}
