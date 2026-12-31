// `/context`, `/compact`, `/usage` and `/insights`: how full this chat is, what was used
// and what it cost, as tables. The terminal has the same
// (`usageReport.ts` and `contextUse.ts` in regent-cli).
import { type Row, call, rows, str } from '@/features/chat/data/commandRpc';
import { t } from '@/shared/i18n/t';
import { USAGE } from '@/shared/kernel/plan';
import { activeSession } from '@/shared/state/activeSession';
import { modelName } from '@/shared/ui/displayModel';
import { plainName, toolName } from '@/shared/ui/toolName';
import { compact } from '@/shared/utils/compact';

const num = (v: unknown): number => (typeof v === 'number' && Number.isFinite(v) ? v : 0);
const row = (v: unknown): Row => (v ?? {}) as Row;
const MOST_TOOLS = 8;

/** A name that somebody chose is words, whatever marks are in it. */
const plain = (text: string): string => text.replace(/\s+/g, ' ').replace(/[\\|`*_[\]<>~]/g, '\\$&');

function share(part: number, whole: number): string {
  if (whole <= 0) return '';
  const percent = Math.round((part / whole) * 100);
  return percent === 0 && part > 0 ? '<1%' : `${percent}%`;
}

type Lines = readonly (readonly string[])[];
/** The first column holds names, the others numbers. What is `below` stands in
 * the same table under its own title, so all numbers are in line. */
function table(head: readonly string[], lines: Lines, ...below: readonly (readonly [string, Lines])[]): string {
  const line = (cells: readonly string[]) => `| ${head.map((_, i) => cells[i] ?? '').join(' | ')} |`;
  const more = below.flatMap(([title, its]) => (its.length === 0 ? [] : [[`**${title}**`], ...its]));
  return [line(head), line(head.map((_, i) => (i === 0 ? '---' : '---:'))), ...[...lines, ...more].map(line)].join('\n');
}
const page = (...parts: readonly string[]): string => parts.filter((part) => part !== '').join('\n\n');

export async function context(): Promise<string> {
  const w = t().commands.use;
  const session = activeSession();
  if (session === undefined) return w.nothingSent;
  const found = row(await call('context.budget', { session_id: session }));
  const [used, room] = [num(found.used), num(found.max)];
  const parts = Object.entries(row(found.parts))
    .map(([name, tokens]) => ({ name: (w.parts as Readonly<Record<string, string>>)[name] ?? name, tokens: num(tokens) }))
    .filter((part) => part.tokens > 0)
    .sort((a, b) => b.tokens - a.tokens);
  const line = (name: string, tokens: number) => [name, compact(tokens), ...(room > 0 ? [share(tokens, room)] : [])];
  const lines = parts.map((part) => line(part.name, part.tokens));
  if (room > 0) lines.push(line(w.free, Math.max(0, room - used)));
  const tools = rows(found.tools).map((tool) => ({ name: toolName(str(tool.name)), tokens: num(tool.est_tokens) }));
  const rest = tools.slice(MOST_TOOLS);
  const others = { name: w.otherTools(rest.length), tokens: rest.reduce((sum, tool) => sum + tool.tokens, 0) };
  const biggest = rest.length > 1 ? [...tools.slice(0, MOST_TOOLS), others] : tools;
  return page(
    room > 0 ? w.fills(compact(used), compact(room), share(used, room)) : '',
    table([w.whatFills, w.about, ...(room > 0 ? [w.ofRoom] : [])], lines, [w.biggestTools, biggest.map((tool) => line(tool.name, tool.tokens))]),
    num(found.compact_at) > 0 ? w.shortens(compact(num(found.compact_at))) : '',
    room > 0 ? '' : w.later,
  );
}

/** `/compact`: like the button in the window above "Context". */
export async function shorten(): Promise<string> {
  const w = t().commands.use;
  const session = activeSession();
  if (session === undefined) return w.nothingSent;
  const done = row(await call('session.compact', { session_id: session }));
  if (done.compacted !== true) return w.nothingOlder;
  return `${w.shortened(compact(num(done.before)), compact(num(done.after)))} ${w.staysInChat}`;
}

const COUNTS = ['calls', 'input', 'cached', 'output', 'priced', 'cost'] as const;
type Sum = { readonly name: string } & Readonly<Record<(typeof COUNTS)[number], number>>;

const sums = (v: unknown): Sum[] =>
  rows(v).map((s) => ({ name: str(s.name), ...Object.fromEntries(COUNTS.map((c) => [c, num(s[c])])) }) as Sum);
const total = (name: string, of: readonly Sum[]): Sum =>
  ({ name, ...Object.fromEntries(COUNTS.map((c) => [c, of.reduce((sum, s) => sum + s[c], 0)])) }) as Sum;

/** With a `+` when other answers in the sum have no known price. */
function price(sum: Sum): string {
  if (sum.priced === 0) return sum.calls === 0 ? '' : t().commands.use.notTold;
  const dollars = sum.cost === 0 ? '$0' : `$${sum.cost.toFixed(sum.cost < 0.01 ? 4 : 2)}`;
  return sum.priced < sum.calls ? `${dollars}+` : dollars;
}

const model = (name: string): string => (name === '' ? t().commands.use.notNoted : plain(modelName(name)));
/** The same model through two providers keeps its two ids. */
const modelAmong = (all: readonly Sum[]) => (name: string): string =>
  all.filter((s) => modelName(s.name) === modelName(name)).length > 1 ? plain(name) : model(name);
/** One without words here is a messaging app. */
function kind(name: string): string {
  const known = t().commands.use.kinds as Readonly<Record<string, string>>;
  return known[name === 'deacon' || name === 'cli' ? 'chat' : name] ?? plain(plainName(name));
}

export async function usage(): Promise<string> {
  const w = t().commands.use;
  const session = activeSession();
  const found = row(await call('usage.get', session === undefined ? {} : { session_id: session }));
  const [today, week] = [row(found.today), row(found.week)];
  const chat = found.chat === undefined ? undefined : row(found.chat);
  const mine = chat === undefined ? [] : [total(w.thisChat, sums(chat.models))];
  const lines = [...mine, total(w.today, sums(today.models)), total(w.week, sums(week.models))];
  const before = num(row(chat?.ever).input) - (mine[0]?.input ?? 0);
  const show = (of: readonly Sum[], label = (name: string) => name): Lines =>
    of.map((s) => [label(s.name), s.calls.toLocaleString(), compact(s.input), share(s.cached, s.input), compact(s.output), price(s)]);
  const [days, models] = [sums(week.days), sums(week.models)];
  const notes = [
    before > 0 ? w.before(compact(before)) : '',
    models.some((s) => s.priced > 0 && s.cost === 0) ? w.zero : '',
    lines.some((s) => s.priced < s.calls) ? w.untold : '',
    found.plan === true ? w.plan(USAGE) : '',
  ];
  return page(
    table(
      [w.used, w.answers, w.read, w.fromCache, w.written, w.price],
      show(lines),
      [`${w.week}: ${w.byModel}`, show(models, modelAmong(models))],
      [`${w.week}: ${w.byKind}`, show(sums(week.kinds), kind)],
      [`${w.week}: ${w.byDay}`, days.length > 1 ? show(days) : []],
    ),
    ...notes,
  );
}

export async function insights(): Promise<string> {
  const w = t().commands.use;
  const found = row(await call('insights.get'));
  const n = (v: unknown) => num(v).toLocaleString();
  const wrong = num(found.turns) - num(found.turns_ok);
  const whole = num(found.input_tokens) + num(found.output_tokens);
  const show = (of: unknown, label: (name: string) => string): Lines =>
    rows(of).map((r) => {
      const [input, output] = [num(r.input), num(r.output)];
      return [label(str(r.name)), n(r.sessions), compact(input), compact(output), share(input + output, whole)];
    });
  const [kinds, tools] = [show(found.kinds, kind), rows(found.tools)];
  return page(
    table(
      [w.soFar, ''],
      [
        [w.sessions, n(found.sessions)],
        [w.messages, n(found.messages)],
        [w.questions, wrong > 0 ? `${n(found.turns)} (${w.wentWrong(n(wrong))})` : n(found.turns)],
        [w.modelAnswers, n(found.api_calls)],
        [w.tokensRead, n(found.input_tokens)],
        [w.tokensWritten, n(found.output_tokens)],
      ],
    ),
    kinds.length === 0
      ? ''
      : table([w.byKind, w.chats, w.read, w.written, w.share], kinds, [w.byModel, show(found.models, model)], [w.biggestChats, show(found.chats, plain)]),
    tools.length === 0 ? '' : table([w.toolsMost, w.times], tools.map((tool) => [toolName(str(tool.name)), n(tool.calls)])),
    w.more,
  );
}
