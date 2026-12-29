// Why a message got no answer, by the engine's names for it (turn_errors.rs).
export const turnError = {
  turnError: {
    anotherModel: 'Choose another model',
    keys: 'API keys',
    no_key: (name: string): string => `Regent has no key for ${name} yet, so he can’t answer.`,
    locked_key: (why: string): string => `The key for this model is locked. ${why}`,
    bad_key: 'The AI provider didn’t accept the key. Check it, or use another one.',
    no_credit: 'The AI provider says your account is out of credit. Top it up there, then try again.',
    credit_busy: 'Your credit is held by requests that are still running. Wait a few seconds and try again.',
    key_limit: 'This key has reached its own spending limit. Raise it at the provider, or use another key.',
    plan_limit: 'Regent can’t use more of your ChatGPT plan right now. The plan can still have plenty: it also has a limit for each app, and you can raise Regent’s.',
    too_many: 'The AI provider is getting too many requests. Wait a few seconds and try again.',
    privacy: 'OpenRouter’s privacy settings block this model: free models learn from what you write. Allow that at openrouter.ai/settings/privacy, or pick the paid one.',
    not_for_you: 'The AI provider says this model isn’t available to your account. Turn it on there, or pick another one.',
    no_such_model: 'The AI provider doesn’t know this model. Its name, or the provider’s address, may be wrong.',
    too_slow: 'The AI provider took too long to answer. Try again, or pick a faster model.',
    server_off: 'The model server on this computer isn’t running. Start it and try again.',
    offline: 'Regent can’t reach the AI provider. Check your internet connection and try again.',
    their_trouble: (code: string): string => `The AI provider has a problem of its own (error ${code}). Try again in a moment, or pick another model.`,
    other: (what: string): string => `The model didn’t answer. ${what}`,
  },
};
