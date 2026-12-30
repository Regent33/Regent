// Settings → Voice → Call voice copy. Its own file for the file-size rule;
// composed in as settings.callVoice.
export const callVoice = {
  title: 'Text-to-speech',
  hint: 'The voice Butler and Regent anywhere (Ctrl + Alt) speak with. Kokoro runs on this computer and is free; a hosted voice sounds more natural and uses your own key.',
  providerLabel: 'Speaks with',
  kokoroNote: 'Uses the Kokoro voice and speed below.',
  privacy: "Regent's spoken replies are sent to {provider} to be turned into speech.",
  ends: '{provider} switches its voices off on {day}. Pick another one before then; without one, Kokoro speaks. A live model from {provider} keeps its voice (Live AI, above).',
  noKey: 'Add your {provider} key above, then pick a voice. It is saved with your other API keys ({var}).',
  keyRow: '{provider} key {n}',
  keyLabel: 'Key',
  keyHint: 'The key the call tries first.',
  switchLabel: 'Switch keys when one fails',
  switchHint: 'When a key is refused, out of credit or rate-limited, the next key speaks instead.',
  voiceLabel: 'Voice',
  voicePick: 'Pick a voice',
  voicesLoading: 'Loading voices…',
  voicesNone: 'No voices came back. Check the key above.',
  modelLabel: 'Model',
  testLabel: 'Test',
  testHint: 'Speaks one short sentence through {provider} and reports how long it took. Nothing is played.',
  testButton: 'Test voice',
  testOk: '{provider} answered in {ms} ms',
  fallback:
    'If {provider} fails mid-call, another voice you have a key for speaks instead (NVIDIA, OpenAI or Deepgram), and Kokoro last.',
} as const;
