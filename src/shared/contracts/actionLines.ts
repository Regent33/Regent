// What a question asks leave for, in lines to read. A tool's arguments come as JSON,
// where a program is one endless line full of "\n" (owner, Blender, 2026-12-29).
// Nothing is ever left out: a yes covers only what can be seen. Where reading it
// nicely could hide something, it stays exactly as it came.

/** Signs that take no place on the screen, other than a line break and a tab. */
const UNSEEN = /[^\P{C}\n\t]/u;

function readable(json: string): string[] | undefined {
  let args: unknown;
  try {
    args = JSON.parse(json);
  } catch {
    return undefined;
  }
  if (typeof args !== 'object' || args === null || Array.isArray(args)) return undefined;
  // Written back it must be the very same text: of a name given twice, for one, only the last is left.
  if (JSON.stringify(args) !== json) return undefined;
  const lines = Object.entries(args).flatMap(([name, value]) => {
    if (typeof value !== 'string') return [`${name}: ${JSON.stringify(value)}`];
    const text = value.replaceAll('\r\n', '\n');
    return text.includes('\n') ? [`${name}:`, ...text.split('\n')] : [`${name}: ${text}`];
  });
  return lines.some((line) => UNSEEN.test(line)) ? undefined : lines;
}

export function actionLines(action: string): string[] {
  const [from, to] = [action.indexOf('{"'), action.lastIndexOf('}') + 1];
  const lines = from >= 0 && to > from ? readable(action.slice(from, to)) : undefined;
  if (lines === undefined) return action.split('\n');
  return [action.slice(0, from).trim(), ...lines, action.slice(to).trim()].filter((line, i, all) => line !== '' || (i > 0 && i < all.length - 1));
}
