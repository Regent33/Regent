// What Regent learned, newest first and under the day it did. Pure.
import { language } from '@/shared/i18n/t';
import type { GraphNode } from './memory';

export interface Learned {
  readonly id: string;
  /** A memory's kind, or `skill`. */
  readonly kind: string;
  readonly name: string;
  /** What a skill is for. */
  readonly detail?: string;
  /** Unix epoch seconds. */
  readonly at: number;
}

/** Memories and the skills Regent wrote itself. Whole conversations are left
 * out: they are where something was learned, not what. `skills` is what
 * `skills.list` answered. */
export function toTimeline(nodes: readonly GraphNode[], skills: unknown): Learned[] {
  const learned: Learned[] = [];
  for (const { id, kind, name, at } of nodes) if (at !== undefined && kind !== 'episode') learned.push({ id, kind, name, at });
  for (const skill of Array.isArray(skills) ? skills : []) {
    const { name, description, learned_at: at } = (skill ?? {}) as Record<string, unknown>;
    if (typeof name !== 'string' || typeof at !== 'number') continue;
    learned.push({ id: `skill:${name}`, kind: 'skill', name, at, ...(typeof description === 'string' && { detail: description }) });
  }
  return learned.sort((a, b) => b.at - a.at);
}

/** Under the days of this computer's own clock. */
export function byDay(
  items: readonly Learned[],
  words: { readonly today: string; readonly yesterday: string },
  now = new Date(),
): { day: string; items: Learned[] }[] {
  const before = new Date(now);
  before.setDate(now.getDate() - 1);
  const nameOf = (date: Date): string => {
    if (date.toDateString() === now.toDateString()) return words.today;
    if (date.toDateString() === before.toDateString()) return words.yesterday;
    const year = date.getFullYear() === now.getFullYear() ? undefined : 'numeric';
    return date.toLocaleDateString(language(), { weekday: 'long', day: 'numeric', month: 'long', year });
  };
  const days = new Map<string, Learned[]>();
  for (const item of items) {
    const day = nameOf(new Date(item.at * 1000));
    const there = days.get(day);
    if (there === undefined) days.set(day, [item]);
    else there.push(item);
  }
  return [...days].map(([day, of]) => ({ day, items: of }));
}
