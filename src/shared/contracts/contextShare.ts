// What fills a chat's window, for the App's window above "Context" and the
// terminal's `/context`: the same parts in the same colours and order.

/** `context.budget`. While an answer runs only the instructions are known. */
export interface Budget {
  readonly used?: number;
  readonly max?: number;
  readonly compact_at?: number | null;
  readonly parts?: Readonly<Record<string, number>>;
  readonly tools?: readonly Entry[];
  /** `null` while an answer runs. */
  readonly tool_defs?: { readonly est_tokens: number } | null;
  readonly lists?: { readonly memory?: readonly Entry[]; readonly skills?: readonly Entry[] };
}
export interface Entry {
  readonly name: string;
  readonly est_tokens: number;
}

const COLORS: Readonly<Record<string, string>> = {
  results: '#5b9bea',
  regent: '#8f74d6',
  tools: '#1fb3ac',
  instructions: '#d9825b',
  you: '#e8b84a',
  memory: '#7fb657',
  skills: '#e27fb0',
  persona: '#9ad0c2',
};
const OTHER = '#b0a48f';

export interface Part {
  readonly id: string;
  readonly tokens: number;
  /** Of the whole window, 0 to 1. */
  readonly share: number;
  /** None for what is free: it takes the colour of an empty bar. */
  readonly color?: string;
}

/** The biggest first; then what is free, and what is kept for shortening: from
 * there on Regent sums up the older part. Nothing while the window isn't known. */
export function contextParts(budget: Budget): readonly Part[] {
  const room = budget.max ?? 0;
  if (room <= 0) return [];
  const used = budget.used ?? 0;
  const kept = budget.compact_at ? Math.max(0, room - Math.max(budget.compact_at, used)) : 0;
  const part = (id: string, tokens: number, color?: string): Part => ({ id, tokens, share: tokens / room, ...(color ? { color } : {}) });
  const filled = Object.entries(budget.parts ?? {})
    .filter(([, tokens]) => tokens > 0)
    .sort((a, b) => b[1] - a[1])
    .map(([id, tokens]) => part(id, tokens, COLORS[id] ?? OTHER));
  return [...filled, part('free', Math.max(0, room - used - kept)), part('kept', kept)].filter((p) => p.tokens > 0);
}

/** So full that the next message has Regent shorten the older part. */
export const soonShorter = (budget: Budget): boolean => budget.compact_at != null && (budget.used ?? 0) >= budget.compact_at;

/** `32.1%`, and `<0.1%` for what is there but tiny. */
export const percent = (share: number): string => (share > 0 && share < 0.001 ? '<0.1%' : `${(share * 100).toFixed(1)}%`);

/** The biggest entries, and the rest as one: `rest` names it by how many. */
export function biggest(entries: readonly Entry[] | undefined, rest: (n: number) => string, most = 8): readonly Entry[] {
  const sorted = [...(entries ?? [])].sort((a, b) => b.est_tokens - a.est_tokens);
  if (sorted.length <= most + 1) return sorted;
  const others = sorted.slice(most);
  return [...sorted.slice(0, most), { name: rest(others.length), est_tokens: others.reduce((sum, e) => sum + e.est_tokens, 0) }];
}
