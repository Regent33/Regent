// Settings → Voice → Device permissions and Live AI copy. Its own file for the
// file-size rule; composed in as settings.deviceAccess and settings.liveVoice.
export const deviceAccess = {
  title: 'Device permissions',
  hint: 'Each check briefly opens the selected device, then releases it. Nothing is saved or sent. Windows may skip the prompt if access is already granted.',
  checkMicrophone: 'Check microphone',
  checkCamera: 'Check camera',
  /** What stands for {kind}. */
  kinds: { microphone: 'microphone', camera: 'camera' },
  waiting: 'Waiting for {kind} access…',
  silent: 'No response. Check Windows Settings → Privacy & security → {kind} and allow desktop apps.',
  confirmed: 'Access confirmed for {device}. The check has stopped.',
  blocked: 'Access blocked. Enable desktop apps under Windows Settings → Privacy & security → {kind}.',
  failed: 'Could not open the {kind}. Check the selected device and close other apps using it.',
  screenNote:
    'Screen sharing is separate. Use Share screen in Butler. Regent anywhere asks before sharing on first use. Press Esc to end sharing.',
} as const;

export const liveVoice = {
  title: 'Live AI',
  invalid: 'Invalid selection',
  off: 'Off',
  hint: 'One model that hears you and speaks back, for Butler and Regent anywhere. Each thing you say goes to the provider you choose, with the pictures you add. When something has to be done, Regent does it on this computer, and the result goes to the provider to be spoken. It may cost money. LocalAI runs on this computer instead: free, and nothing leaves it. Typed messages keep using Regent.',
  modelLabel: 'Live model',
  modelNone: 'Keep your standard voice settings.',
  modelOff: 'Off (standard voice)',
  audio: '{provider} · PCM {in} kHz in, {out} kHz out',
  keyLabel: 'API key',
  keyHint: 'Model access depends on your account.',
  keySelect: 'Live API key',
  slot: 'Slot {n}  {masked}',
  keysNote:
    'Shared keys for GPT-Live, GPT-Realtime, Gemini Live and Qwen Omni. Select a model in Voice → Live AI. Changing a key here also updates other uses of that slot.',
  workspaceLabel: 'Singapore workspace',
  workspaceId: 'Workspace ID',
  addressLabel: 'Address',
  addressHint: 'Start LocalAI with a voice pipeline model, and put that model’s name at the end.',
  addressInput: 'LocalAI address',
  addressPlaceholder: 'ws://127.0.0.1:8080/v1/realtime?model=my-voice',
  noKey: 'Choose a saved slot or add {var} under API keys, Live AI.',
  checking: 'Checking…',
  test: 'Test connection',
  testPaid: 'Test connection (charges may apply)',
  testLocalOk: 'LocalAI answered.',
  testOk: 'Session accepted. No microphone audio sent.',
  testFailed: 'Check the saved model and key, then try again.',
  testNoServer: 'Unable to reach the voice server. Reopen Regent and try again.',
  saving: 'Saving…',
  useLocal: 'Use LocalAI',
  useCloud: 'Allow cloud audio and apply',
  useStandard: 'Use standard voice',
} as const;
