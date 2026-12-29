// What the engine last answered to the questions pages and pop-ups ask when
// they open (`deaconRead`), so that they open full and are brought up to date a
// moment later. Held in memory only, and gone with the window.
interface Kept {
  /** To tell whether a new answer says anything new. */
  readonly text: string;
  readonly value: unknown;
}

const kept = new Map<string, Kept>();

const keyOf = (method: string, params: object) => `${method} ${JSON.stringify(params)}`;

export const recall = (method: string, params: object): Kept | undefined => kept.get(keyOf(method, params));

export function remember(method: string, params: object, value: unknown): Kept {
  const now = { text: JSON.stringify(value) ?? '', value };
  kept.set(keyOf(method, params), now);
  return now;
}

const CHANGES =
  /[._](set|unset|activate|save|add|create|remove|delete|rename|switch|pin|unpin|forget|approve|reject|opt_in|opt_out|set_enabled|move|undo|start|edit|label|finish)$/;
/** One file and one key store stand behind all of these. */
const SETTINGS = new Set(['config', 'model', 'env', 'keys', 'providers', 'voice', 'gatekeeper', 'generation', 'tools']);
const areaOf = (method: string) => {
  const area = method.split('.', 1)[0] ?? method;
  return SETTINGS.has(area) ? 'settings' : area;
};

/** After a change, what was remembered of the same area may be untrue: a switch
 * would show its old side and slide over. */
export function forgetAfter(method: string): void {
  if (!CHANGES.test(method)) return;
  const area = areaOf(method);
  for (const key of kept.keys()) if (areaOf(key) === area) kept.delete(key);
}
