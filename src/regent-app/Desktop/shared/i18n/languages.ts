// The languages the App speaks, each named as its speakers call it. English is
// always there; the others are loaded when they are the one in use.
import type { Translation } from './words';

export const LANGUAGES: readonly { readonly id: string; readonly name: string }[] = [
  { id: 'en', name: 'English' },
  { id: 'fil', name: 'Filipino' },
  { id: 'es', name: 'Español' },
  { id: 'zh', name: '简体中文' },
  { id: 'ja', name: '日本語' },
  { id: 'de', name: 'Deutsch' },
  { id: 'fr', name: 'Français' },
  { id: 'ru', name: 'Русский' },
  { id: 'zh-Hant', name: '繁體中文' },
];

/** One line for each language: `de: () => import('./de')`. */
export const LOADERS: Record<string, () => Promise<{ words: Translation }>> = {
  fil: () => import('./fil'),
  es: () => import('./es'),
  zh: () => import('./zh'),
  ja: () => import('./ja'),
  de: () => import('./de'),
  fr: () => import('./fr'),
  ru: () => import('./ru'),
  'zh-Hant': () => import('./zh-Hant'),
};

/** The one that fits what this computer asks for ("de-AT", "zh-Hant-TW"). */
export function closest(asked: readonly string[], known: readonly string[] = LANGUAGES.map((l) => l.id)): string {
  for (const want of asked) {
    const tag = want.toLowerCase();
    // Taiwan, Hong Kong and Macau write the traditional script.
    if (/^zh\b.*\b(hant|tw|hk|mo)\b/.test(tag) && known.includes('zh-Hant')) return 'zh-Hant';
    const base = tag.split('-')[0] === 'tl' ? 'fil' : tag.split('-')[0];
    if (known.includes(base)) return base;
  }
  return 'en';
}
