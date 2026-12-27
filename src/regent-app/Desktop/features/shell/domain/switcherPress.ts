// What each key does to the Ctrl+Tab switcher. Pure, so every rule is tested.

/** The subset of KeyboardEvent this needs. */
export interface Press {
  readonly type: string;
  readonly key: string;
  readonly ctrlKey: boolean;
  readonly shiftKey: boolean;
  readonly altKey: boolean;
  readonly metaKey: boolean;
}

export interface Switcher {
  readonly query: string;
  readonly at: number;
  /** Something was typed: Ctrl may be let go, and Enter opens. */
  readonly typing: boolean;
}

/** `first` is where it opens: the chat before this one. Undefined means the key
 * is not the switcher's. */
export function press(
  now: Switcher | undefined,
  key: Press,
  count: number,
  first: number,
): Switcher | 'open' | 'cancel' | undefined {
  if (now === undefined) {
    if (key.type !== 'keydown' || key.key !== 'Tab' || !key.ctrlKey || key.altKey || key.metaKey) return undefined;
    return { query: '', at: Math.min(key.shiftKey ? count - 1 : first, Math.max(count - 1, 0)), typing: false };
  }
  if (key.type !== 'keydown') return key.key === 'Control' && !now.typing ? 'open' : undefined;
  const move = (step: number): Switcher => ({ ...now, at: count === 0 ? 0 : (now.at + step + count) % count });
  const type = (query: string): Switcher => ({ query, at: 0, typing: true });
  switch (key.key) {
    case 'Tab':
      return move(key.shiftKey ? -1 : 1);
    case 'ArrowDown':
      return move(1);
    case 'ArrowUp':
      return move(-1);
    case 'Enter':
      return count === 0 ? 'cancel' : 'open';
    case 'Escape':
      return 'cancel';
    case 'Backspace':
      return key.ctrlKey ? type(now.query.slice(0, -1)) : undefined;
    default:
      // With Ctrl held a letter is a shortcut, not text: the field never gets it.
      return key.ctrlKey && !key.altKey && key.key.length === 1 ? type(now.query + key.key) : undefined;
  }
}
