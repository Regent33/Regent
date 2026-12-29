// Settings, API keys: subscriptions, signed in to or with credit for a key.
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
  claude: "Anthropic doesn't let other apps sign in with a plan. Max, Ultra and Team plans do include monthly credit for an API key. Claim it, then add the key under Anthropic below.",
  google: "Google doesn't let other apps sign in either. AI Pro and Ultra plans do include monthly credit for an API key. Claim it, then add the key under Google Gemini below.",
  others: 'Other plans',
  othersHint: 'OpenCode Go, Alibaba, Xiaomi MiMo, StepFun, MiniMax and Ollama give you a key with their plan. Add it below, under the name of the plan.',
  how: 'How to claim it',
} as const;
