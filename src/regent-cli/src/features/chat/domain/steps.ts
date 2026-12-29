// What a step works on and the lines it writes, from what the engine says as it
// begins. The App tells the same in its own way (eventDetails.ts there).

export interface StepLine {
  readonly sign: "+" | "-" | " ";
  readonly text: string;
}

export interface Step {
  /** A file, a command or what is searched for. */
  readonly on?: string;
  readonly adds?: number;
  readonly dels?: number;
  /** All of the file is written: what stood there before is gone. */
  readonly whole?: true;
  /** The first lines it writes, and how many more there are. */
  readonly lines?: readonly StepLine[];
  readonly more?: number;
}

/** So many lines of a change stand in the chat; `/diff` has the rest. */
const SHOWN = 8;
const ON = 90;

type Fields = Record<string, unknown>;
const text = (value: unknown): string | undefined =>
  typeof value === "string" && value !== "" ? value : undefined;

function args(summary: unknown): Fields {
  try {
    return Object(JSON.parse(text(summary) ?? "{}")) as Fields;
  } catch {
    return {}; // cut off by the engine: it is only a hint
  }
}

/** One line, without the folder that is open. */
export function short(what: string, cwd: string): string {
  const plain =
    what
      .replace(/^\\\\\?\\/, "")
      .split("\n")[0]
      ?.trim() ?? "";
  const from = `${cwd.replace(/[\\/]+$/, "")}/`.replaceAll("\\", "/").toLowerCase();
  const inside = plain.replaceAll("\\", "/").toLowerCase().startsWith(from);
  const line = inside ? plain.slice(from.length) : plain;
  return line.length > ON ? `${line.slice(0, ON)}…` : line;
}

const split = (code: string) => code.replace(/\n$/, "").split("\n");

/** A replaced piece: what is the same at both ends stands there once. */
function replaced(before: string, after: string): StepLine[] {
  const [a, b] = [split(before), split(after)];
  let start = 0;
  while (start < Math.min(a.length, b.length) && a[start] === b[start]) start++;
  let end = 0;
  const most = Math.min(a.length, b.length) - start;
  while (end < most && a[a.length - 1 - end] === b[b.length - 1 - end]) end++;
  const lines = (sign: "+" | "-", all: string[]): StepLine[] =>
    all.slice(start, all.length - end).map((line) => ({ sign, text: line }));
  return [...lines("-", a), ...lines("+", b)];
}

function patched(patch: string): StepLine[] {
  return split(patch).flatMap((line): StepLine[] =>
    /^[+-]/.test(line) ? [{ sign: line[0] as "+" | "-", text: line.slice(1) }] : [],
  );
}

function written(detail: Fields): StepLine[] | undefined {
  const [before, after, patch] = ["before", "after", "patch"].map((key) => text(detail[key]));
  if (patch !== undefined) return patched(patch);
  if (detail.kind === "replace") return replaced(before ?? "", after ?? "");
  return after === undefined ? undefined : split(after).map((line) => ({ sign: "+", text: line }));
}

export function stepOf(params: Fields): Step {
  const given = args(params.args_summary);
  const detail = Object(params.args_detail) as Fields;
  const files = [...(text(detail.patch) ?? "").matchAll(/^\*\*\* \w+ File: (.+)$/gm)];
  const names = files.map((file) => file[1]?.trim()).join(", ");
  const on =
    text(detail.path) ??
    text(names) ??
    ["command", "path", "pattern", "query", "url", "name"].map((k) => text(given[k])).find(Boolean);
  const lines = written(detail);
  const count = (sign: string) => lines?.filter((line) => line.sign === sign).length ?? 0;
  return {
    ...(on === undefined ? {} : { on }),
    ...(lines === undefined
      ? {}
      : {
          adds: count("+"),
          dels: count("-"),
          ...(detail.kind === "write" ? { whole: true as const } : {}),
          lines: lines.slice(0, SHOWN),
          more: Math.max(0, lines.length - SHOWN),
        }),
  };
}
