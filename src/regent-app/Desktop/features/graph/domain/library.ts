// The Library (second brain): what `library.add` and `library.check` answer,
// checked. Pure.

/** What asking the model takes, before anything is sent. */
export interface Cost {
  /** Tokens: about what the model reads, and the most it writes. */
  readonly reads: number;
  readonly writes: number;
  readonly model: string;
}

export interface Price extends Cost {
  readonly name: string;
  readonly bytes: number;
}

export interface Added {
  readonly source: string;
  /** Titles, which are the ids of the pages on the graph. */
  readonly pages: readonly string[];
  readonly read: number;
  readonly wrote: number;
}

/** Something to look at on these pages: a broken link, two lines that disagree. */
export interface Finding {
  readonly pages: readonly string[];
  readonly text: string;
}

const num = (v: unknown): number => (typeof v === 'number' && Number.isFinite(v) ? v : 0);
const str = (v: unknown): string => (typeof v === 'string' ? v : '');
const strings = (v: unknown): string[] => (Array.isArray(v) ? v.filter((s) => typeof s === 'string') : []);

export function toCost(value: unknown): Cost {
  const v = (value ?? {}) as Record<string, unknown>;
  return { reads: num(v.reads), writes: num(v.writes), model: str(v.model) };
}

/** What it found; a finding without a page to open or words to read is left out. */
export function toFindings(value: unknown): Finding[] {
  const { findings } = (value ?? {}) as Record<string, unknown>;
  if (!Array.isArray(findings)) return [];
  return findings
    .map((f) => ({ pages: strings(f?.pages), text: str(f?.text) }))
    .filter(({ pages, text }) => pages.length > 0 && text !== '');
}

/** The name it already has in the Library, or the price to say yes to. */
export function toOffer(value: unknown): { already: string } | { price: Price } {
  const v = (value ?? {}) as Record<string, unknown>;
  if (typeof v.already === 'string') return { already: v.already };
  return { price: { name: str(v.name), bytes: num(v.bytes), ...toCost(v) } };
}

export function toAdded(value: unknown): Added {
  const v = (value ?? {}) as Record<string, unknown>;
  return { source: str(v.source), pages: strings(v.pages), read: num(v.read), wrote: num(v.wrote) };
}

/** What people paste around a path or link: spaces, and the quotes of "Copy as path". */
export const cleanFrom = (typed: string): string => typed.trim().replace(/^"(.*)"$/, '$1').trim();

/** "report.pdf" from a path or link, to say what is being read. */
export const shortName = (from: string): string => {
  const last = from.replace(/[\\/]+$/, '').split(/[\\/]/).pop();
  return last === undefined || last === '' ? from : last;
};

/** The Library's index file: showing it opens the folder it is in. */
export const indexFile = (folder: string): string => `${folder}${folder.includes('\\') ? '\\' : '/'}index.md`;
