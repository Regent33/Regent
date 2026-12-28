const rule = new Intl.PluralRules('ru');

/** The word that goes with `n`: 1 чат, 3 чата, 7 чатов. */
export const form = (n: number, one: string, few: string, more: string): string =>
  ({ one, few } as Partial<Record<Intl.LDMLPluralRule, string>>)[rule.select(n)] ?? more;
export const many = (n: number, one: string, few: string, more: string): string =>
  `${n.toLocaleString('ru')} ${form(n, one, few, more)}`;
