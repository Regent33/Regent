// A tool's name as a person reads it. One without words here (a connector's, or
// a newer engine's) loses its underscores: `find_sounds` is "Find sounds".
import { t } from '@/shared/i18n/t';

export function toolName(name: string): string {
  const known = t().chat.toolNames;
  if (Object.hasOwn(known, name)) return known[name as keyof typeof known];
  // `mcp__linear__create_issue`: the connector, then what it did.
  return plainName(name.replace(/^mcp__?/, '').replace(/__/g, ': '));
}

/** `writing-plans` and `apply_patch` as words: "Writing plans", "Apply patch". */
export function plainName(name: string): string {
  const words = name.replace(/[_-]+/g, ' ').trim();
  return words.charAt(0).toUpperCase() + words.slice(1);
}

/** Regent fetching more of his own tools: nothing for the person. */
export const isInner = (name: string): boolean => name === 'load_tools';
