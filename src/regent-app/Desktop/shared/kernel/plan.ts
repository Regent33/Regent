// A ChatGPT plan as a provider: how it stands (`chatgpt.status`), and the pages
// it is looked after on.
export const USAGE = 'https://chatgpt.com/settings/usage';
export const CLAUDE_CREDIT = 'https://support.claude.com/en/articles/17154008-monthly-api-credits-for-max-ultra-and-team-plans';
export const GOOGLE_CREDIT = 'https://aistudio.google.com/docs/google-ai-plans';

export interface Plan {
  readonly signedIn: boolean;
  readonly who?: string;
  /** Their browser has the page open, and they haven't finished there. */
  readonly waiting: boolean;
  /** Why the last attempt failed. */
  readonly error?: string;
  /** Somebody signed in here before: the next page is for that account. */
  readonly known: boolean;
}

const text = (value: unknown): string | undefined => (typeof value === 'string' && value !== '' ? value : undefined);

export function toPlan(value: unknown): Plan {
  const v = (value ?? {}) as Record<string, unknown>;
  return { signedIn: v.signed_in === true, who: text(v.who), waiting: v.waiting === true, error: text(v.error), known: v.known === true };
}

/** The page to sign in on. Nobody else's is opened. */
export function signInPage(value: unknown): string | undefined {
  const url = text((value as Record<string, unknown> | null)?.url);
  return url?.startsWith('https://auth.openai.com/') === true ? url : undefined;
}
