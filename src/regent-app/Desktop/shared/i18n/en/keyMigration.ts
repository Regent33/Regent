// Settings -> API keys: the banner offering to move a key stored under a
// generic var to its provider's own var (A5). The consequence comes first: a
// provider without its own key fails its calls.
export const keyMigration = {
  title: 'Some providers have no key of their own',
  hint: 'Their calls fail until each has a key. Nothing moves until you click.',
  /**
   * `name` is the provider as Settings names it ("OpenAI", "OpenAI speech"); without one the row names the variable.
   * `rebind`: the key is shared, so adding a key alone changes nothing until Move points the provider at it.
   */
  consequence: (name: string | undefined, from: string, to: string, rebind = false): string => {
    const then = rebind ? `, then press Move to point ${name ?? 'the provider'} at it` : '';
    return name === undefined
      ? `No key is set in ${to}, so those calls fail. If ${from} holds that key, move it; if not, add one${then}.`
      : `${name} has no key of its own. If ${from} holds your ${name} key, move it; if not, add a ${name} key${then}.`;
  },
  move: 'Move',
  /** The button's whole name, so a screen reader can tell the rows apart. */
  moveNamed: (from: string, to: string, name?: string): string =>
    `Move ${from} to ${to}${name === undefined ? '' : ` for ${name}`}`,
} as const;
