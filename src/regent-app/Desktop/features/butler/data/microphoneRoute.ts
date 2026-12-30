import { voiceLanguageHint } from '@/shared/infrastructure/voice/protocol';

export function microphoneRoute(base: string, live: string | null, note: string | undefined, continues: boolean): URL {
  const url = new URL(live ? '/call/live' : '/call/turn', base);
  if (live) url.searchParams.set('model', live);
  // To this computer's own voice server, which never sends it to a live model:
  // it is for Regent, when the model passes something on.
  if (note) url.searchParams.set('note', note);
  if (!live && continues) url.searchParams.set('continues', '1');
  const language = voiceLanguageHint(typeof navigator === 'undefined' ? undefined : navigator.language);
  if (language) url.searchParams.set('language', language);
  return url;
}
