// The groups skills and tools are listed under. They come from free-form tags,
// so many hold a single thing: a heading and a filter for one row help nobody.

const readable = (tag: string): string => {
  const words = tag.replaceAll(/[-_]+/g, ' ').trim().toLowerCase();
  return words.charAt(0).toUpperCase() + words.slice(1);
};

/** First tags of what only a programmer needs. */
const CODING = new Set(['process', 'review', 'implementation', 'reverse-engineering', 'security', 'debugging', 'testing', 'github', 'spike']);
export const isCoding = (tag: string | undefined): boolean => tag !== undefined && CODING.has(tag.toLowerCase());

/** By name, but `first` before all others and `last` behind them. */
export const inOrder = (first?: string, last?: string) => (a: string, b: string): number =>
  Number(b === first) - Number(a === first) || Number(a === last) - Number(b === last) || a.localeCompare(b);

/** Does a word in `text` start with what was typed? "git" is not in "digits".
 *  Without spaces between words (Chinese, Japanese), anywhere will do. */
export function found(text: string, typed: string): boolean {
  const words = (s: string) => s.toLowerCase().replaceAll(/[^\p{L}\p{N}]+/gu, ' ').trim();
  const query = words(typed);
  if (/[\p{Script=Han}\p{Script=Hiragana}\p{Script=Katakana}]/u.test(query)) return words(text).includes(query);
  return ` ${words(text)}`.includes(` ${query}`);
}

/** Names the group of a tag. `tags` is everything there is, not only what a
 *  search found, so a thing stays in its group while you type. */
export function grouping(
  tags: readonly (string | undefined)[],
  other: string,
): (tag: string | undefined) => string {
  const sizes = new Map<string, number>();
  for (const tag of tags) {
    if (tag !== undefined) sizes.set(readable(tag), (sizes.get(readable(tag)) ?? 0) + 1);
  }
  return (tag) => {
    const name = readable(tag ?? '');
    return (sizes.get(name) ?? 0) > 1 ? name : other;
  };
}
