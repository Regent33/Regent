// One line of a Regent log, taken apart for the Logs page.
export type LogLevel = 'info' | 'warn' | 'error';

export interface LogLine {
  /** `08:01:09`, or nothing for the voice server's lines: it writes no times. */
  readonly time?: string;
  readonly level: LogLevel;
  /** The part of Regent that wrote it, short: `tools, shell`. */
  readonly from?: string;
  readonly text: string;
}

const LINE = /^\d{4}-\d\d-\d\dT(\d\d:\d\d:\d\d)\S*\s+([A-Z]+)\s+(.*)$/;
// `turn{id=4}: regent_agent::application::turn: text`: spans first, then the module.
const FROM = /^(?:[\w-]+(?:\{[^}]*\})?:)*?\s*((?:\w+::)*\w+): (.*)$/;
const LEVELS: Record<string, LogLevel> = { ERROR: 'error', WARN: 'warn' };

export function logLine(raw: string): LogLine {
  const parts = LINE.exec(raw);
  if (!parts) return { level: /error|failed|panicked/i.test(raw) ? 'error' : /warn|did not|could not/i.test(raw) ? 'warn' : 'info', text: raw };
  const [, time, level = '', rest = ''] = parts;
  const [, module, text] = FROM.exec(rest) ?? [];
  const names = module?.split('::') ?? [];
  const from = [names[0]?.replace(/^regent_/, ''), names.length > 1 ? names.at(-1) : undefined].filter(Boolean).join(', ');
  return { time, level: LEVELS[level] ?? 'info', ...(from ? { from } : {}), text: text ?? rest };
}

/** The lines as entries: what has no time of its own goes with the line above. */
export function logEntries(lines: readonly string[]): readonly LogLine[] {
  const dated = lines.some((line) => LINE.test(line));
  const out: LogLine[] = [];
  for (const raw of lines) {
    const last = out.at(-1);
    if (dated && last && !LINE.test(raw)) out[out.length - 1] = { ...last, text: `${last.text}\n${raw}` };
    else out.push(logLine(raw));
  }
  return out;
}
