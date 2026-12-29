// What a provider says about a saved key (`env.check`), in words. "No credit"
// and "this key's own limit is used up" are put right in different places.
import { t } from '@/shared/i18n/t';

export interface KeyCheck {
  readonly state: 'works' | 'used_up' | 'refused';
  readonly limit?: number | null;
  readonly left?: number | null;
}

/** Only OpenRouter can be asked, and it costs nothing. */
export const canCheck = (name: string): boolean => /^OPENROUTER_API_KEY(_\d+)?$/.test(name);

const dollars = (n: number) => `$${n.toFixed(2)}`;

export function checkLine(check: KeyCheck): { readonly text: string; readonly good: boolean } {
  const s = t().settings.apiKeys.check;
  if (check.state === 'refused') return { text: s.refused, good: false };
  const limit = typeof check.limit === 'number' ? dollars(check.limit) : undefined;
  if (check.state === 'used_up') return { text: s.usedUp.replace('{limit}', limit ?? ''), good: false };
  if (limit === undefined || typeof check.left !== 'number') return { text: s.noLimit, good: true };
  return { text: s.left.replace('{left}', dollars(check.left)).replace('{limit}', limit), good: true };
}
