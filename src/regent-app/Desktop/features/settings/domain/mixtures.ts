// Several models on one question (`mom` in config.yaml): each answers by
// itself, then one writes the final answer.

/** Each is a paid call, and one word starts them all. The engine has the same limit. */
export const MOST_ANSWERS = 8;

export interface Mixture {
  readonly name: string;
  readonly answers: readonly string[];
  readonly final: string;
}

export function mixtures(raw: unknown): readonly Mixture[] {
  if (typeof raw !== 'object' || raw === null) return [];
  return Object.entries(raw as Record<string, unknown>)
    .map(([name, group]) => {
      const { proposers, aggregator } = (group ?? {}) as Record<string, unknown>;
      return {
        name,
        answers: Array.isArray(proposers) ? proposers.filter((p): p is string => typeof p === 'string') : [],
        final: typeof aggregator === 'string' ? aggregator : '',
      };
    })
    .sort((a, b) => a.name.localeCompare(b.name));
}

/** One word, because `/mom run <name> <question>` ends the name at a space. */
export const toName = (typed: string): string => typed.trim().toLowerCase().replace(/[\s.]+/g, '-');

/** The whole section with this one added, so what the App doesn't show stays. */
export const withMixture = (raw: unknown, { name, answers, final }: Mixture): Record<string, unknown> => ({
  ...((raw ?? {}) as Record<string, unknown>),
  [name]: { proposers: answers, aggregator: final },
});

export function withoutMixture(raw: unknown, name: string): Record<string, unknown> {
  const { [name]: _gone, ...rest } = (raw ?? {}) as Record<string, unknown>;
  return rest;
}
