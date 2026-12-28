// The closed option sets Settings → Voice offers: Whisper sizes and
// languages, the bundled Kokoro speakers, and curated model ids per speech
// provider. Split from VoiceSection (file-size rule).
import { language, t } from '@/shared/i18n/t';

// The whisper release sizes regent-voice-server's sherpa-onnx download
// actually fetches (`sherpa-onnx-whisper-<size>.tar.bz2`), for REGENT_WHISPER_SIZE.
// Kept as an explicit list rather than a live catalog: unlike chat models
// there's no `voice.models`-style enumeration for this axis, and it's a
// closed, rarely-changing set.
export const WHISPER_SIZES = ['tiny', 'base', 'small', 'medium', 'large-v3'] as const;

// Whisper language pin. "" = auto-detect (the multilingual default); pinning a
// language stops the detector flipping to another tongue under background
// noise and hallucinating. Codes are ISO 639-1, matching sherpa's recognizer.
const WHISPER_LANGS = ['en', 'zh', 'ja', 'ko', 'es', 'fr', 'de'] as const;

/** Each language named in the App's own. */
export function whisperLangs(): readonly { value: string; label: string }[] {
  const names = new Intl.DisplayNames(language(), { type: 'language' });
  const named = (code: string) => names.of(code) ?? code;
  return [
    { value: '', label: t().settings.voice.whisperLangAuto },
    ...WHISPER_LANGS.map((value) => ({ value, label: named(value).charAt(0).toLocaleUpperCase(language()) + named(value).slice(1) })),
  ];
}

// The kokoro-en-v0_19 bundle regent-voice-server downloads ships exactly these
// 11 speakers, in voices-file index order (REGENT_KOKORO_SPEAKER is the index).
// A closed set like WHISPER_SIZES — there's no enumeration op for it.
export const KOKORO_VOICES = [
  'Bella and Sarah together (American female)',
  'Bella (American female)',
  'Nicole (American female)',
  'Sarah (American female)',
  'Sky (American female)',
  'Adam (American male)',
  'Michael (American male)',
  'Emma (British female)',
  'Isabella (British female)',
  'George (British male)',
  'Lewis (British male)',
] as const;

// Curated model options per builtin speech provider (registry.rs names).
// Same bar as the deacon's chat provider_catalog: only ids verifiable from
// the providers' own docs or this repo's own defaults; a provider that's
// absent still gets a dropdown (current value + Custom…). `local` names the
// engines actually bundled in regent-voice-server; Whisper size is configured
// separately below.
export const ASR_MODELS: Record<string, readonly string[]> = {
  local: ['whisper'],
  groq: ['whisper-large-v3-turbo', 'whisper-large-v3'],
  openai: ['gpt-transcribe', 'gpt-4o-transcribe', 'gpt-4o-mini-transcribe', 'whisper-1'],
  mistral: ['voxtral-mini-latest', 'voxtral-small-latest'],
};
export const TTS_MODELS: Record<string, readonly string[]> = {
  local: ['kokoro-en-v0_19'],
  openai: ['gpt-4o-mini-tts', 'tts-1', 'tts-1-hd'],
  minimax: ['speech-02-hd', 'speech-02-turbo'],
  gemini: ['gemini-2.5-flash-preview-tts', 'gemini-2.5-pro-preview-tts'],
  edge: ['en-US-AriaNeural', 'en-US-GuyNeural', 'en-GB-SoniaNeural'],
};
