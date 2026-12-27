export const callListen = {
  title: 'Speech-to-text',
  hint: 'Kung paano ka naririnig ni Butler at ng Regent kahit saan (Ctrl + Alt). Libre ang pakikinig sa computer na ito, at dito lang ang boses mo. Ang online ay gumagamit ng sarili mong key.',
  providerLabel: 'Nakikinig gamit ang',
  whisperNote: 'Ginagamit ang laki at wika ng Whisper sa ibaba.',
  localLabel: 'Recognizer',
  localHint:
    'Sa Awtomatiko, Parakeet ang nakikinig sa English, na mas mabilis at mas kaunti ang mali. Isang beses itong magda-download (mga 500 MB) kung may espasyo, habang nakikinig pa rin ang Whisper. Laging Whisper ang gamit sa ibang wika.',
  localAuto: 'Awtomatiko',
  localWhisper: 'Whisper lang',
  privacy: 'Ipinapadala sa {provider} ang sinasabi mo sa call para maisulat.',
  modelLabel: 'Model',
  testLabel: 'Test',
  testHint: 'Nagpapadala ng kalahating segundong katahimikan sa {provider} para suriin ang key, at sinasabi kung gaano ito katagal.',
  testButton: 'I-test',
  fallback:
    'Kapag pumalya ang {provider}, ibang speech-to-text na may key ka ang makikinig sa turn na iyon, at ang computer na ito ang huli.',
} as const;
