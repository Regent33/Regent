// The words of the language in use. Which one that is, is settled before the
// first paint (`loadWords`); picking another one loads the page again, so text
// that was worked out once is never left in the old language.
import { en } from './en';
import { closest, LANGUAGES, LOADERS } from './languages';
import { type Words, withEnglish } from './words';

const KEY = 'regent.language';
let words: Words = en;
let used = 'en';

export const t = (): Words => words;
/** For dates and numbers. */
export const language = (): string => used;
/** For a clock and the order of a date: this computer's own way (24 hours or 12)
 * when it speaks the App's language, else that language's. */
export const placeLanguage = (): string => [...(navigator.languages ?? [])].find((l) => l.split('-')[0] === used.split('-')[0]) ?? used;

const known = (id: string | null): id is string => LANGUAGES.some((l) => l.id === id);

/** What was picked; `system` follows this computer. */
export function pickedLanguage(): string {
  try {
    const saved = window.localStorage.getItem(KEY);
    return known(saved) ? saved : 'system';
  } catch {
    return 'system';
  }
}

export async function loadWords(): Promise<void> {
  const picked = pickedLanguage();
  const wanted = picked === 'system' ? closest(navigator.languages) : picked;
  if (wanted === 'en' || !known(wanted)) return;
  try {
    words = withEnglish(en, (await LOADERS[wanted]()).words);
    used = wanted;
    document.documentElement.lang = wanted;
  } catch {
    // The file is missing or damaged: the App opens in English.
  }
}

export function pickLanguage(id: string): void {
  try {
    if (id === 'system') window.localStorage.removeItem(KEY);
    else window.localStorage.setItem(KEY, id);
  } catch {
    return; // nothing would be left of it after the reload
  }
  window.location.reload();
}

/** The other windows (Regent anywhere) follow. */
export function followLanguage(): void {
  window.addEventListener('storage', (e) => {
    if (Object.is(e['key'], KEY)) window.location.reload();
  });
}
