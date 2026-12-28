// Settings → Voice → Voice input copy. Its own file for the file-size rule;
// composed in as settings.callListen.
export const callListen = {
  title: 'Speech-to-text',
  hint: 'How Butler and Regent anywhere (Ctrl + Alt) hear you. Listening on this computer is free, and your voice stays here. A hosted one uses your own key.',
  providerLabel: 'Hears you with',
  whisperNote: 'Uses the Whisper size and language below.',
  localLabel: 'Recognizer',
  localHint:
    'Automatic hears English with Parakeet, which is faster and makes fewer mistakes. It downloads once (about 500 MB) if there is room, while Whisper keeps listening. Other languages always use Whisper.',
  localAuto: 'Automatic',
  localWhisper: 'Whisper only',
  privacy: 'What you say in a call is sent to {provider} to be written down.',
  modelLabel: 'Model',
  testLabel: 'Test',
  testHint: 'Sends half a second of silence to {provider} to check the key, and reports how long it took.',
  testButton: 'Test',
  fallback:
    'If {provider} fails, another speech-to-text you have a key for hears that turn instead, and this computer last.',
} as const;
