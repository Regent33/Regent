// Settings, API keys: subscriptions, signed in to or with a key of their own.
export const plans = {
  title: 'Your subscriptions',
  /** The provider, in lists of providers. */
  name: 'ChatGPT plan',
  chatgpt: "Use OpenAI's models on your Go, Plus, Pro or Business plan, without an API key.",
  signIn: 'Continue with ChatGPT',
  another: 'Another account',
  waiting: 'Your browser is open. Finish signing in there.',
  again: 'Open the page again',
  signedIn: (who: string | undefined): string => `Signed in${who === undefined ? '' : ` as ${who}`}. Its models are on the Model page now.`,
  usage: 'Manage usage',
  signOut: 'Sign out',
  using: 'You are using your ChatGPT plan.',
  others: 'Other plans',
  othersHint: 'Each of these comes with a key of its own. The plans of MiniMax and Ollama work with their usual key, under LLM providers.',
} as const;
