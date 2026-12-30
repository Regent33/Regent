// The tables of `/usage` and `/insights`, from the engine's sums. Pure.
import { displayModel } from "@shared/ui/displayModel.ts";
import { type Column, renderTable } from "@shared/ui/table.ts";
import { toolWords } from "@shared/utils/toolWords.ts";

/** `cost` is in dollars, and that of the `priced` calls alone. */
export interface Sum {
  readonly name: string;
  readonly calls: number;
  readonly input: number;
  readonly cached: number;
  readonly output: number;
  readonly priced: number;
  readonly cost: number;
}
interface Part {
  readonly models: readonly Sum[];
  readonly kinds: readonly Sum[];
}
export interface Usage {
  readonly chat?: Part & { readonly ever: { readonly input: number; readonly output: number } };
  readonly today: Part;
  readonly week: Part & { readonly days: readonly Sum[] };
  /** A ChatGPT plan is set up. */
  readonly plan: boolean;
}
interface Ever {
  readonly name: string;
  readonly sessions: number;
  readonly input: number;
  readonly output: number;
}
export interface Insights {
  readonly sessions: number;
  readonly turns: number;
  readonly turns_ok: number;
  readonly input_tokens: number;
  readonly output_tokens: number;
  readonly api_calls: number;
  readonly messages: number;
  readonly kinds?: readonly Ever[];
  readonly models?: readonly Ever[];
  readonly chats?: readonly Ever[];
  readonly tools?: readonly { readonly name: string; readonly calls: number }[];
}

export const PLAN_PAGE = "https://chatgpt.com/settings/usage";

const KINDS: Readonly<Record<string, string>> = {
  deacon: "Chats",
  cli: "Chats",
  code: "Coding",
  background: "Background jobs",
  cron: "Scheduled tasks",
  kanban: "Board tasks",
  delegate: "Agents",
  explore: "Looking around in files",
  review: "Learning from chats",
  title: "Naming chats",
  aside: "Side questions",
  library: "Library",
  distill: "Tidying what it knows",
  mom: "Several models together",
  check: "Checking a model",
};
/** One without words here is a messaging app. */
const kind = (name: string) => KINDS[name] ?? name.charAt(0).toUpperCase() + name.slice(1);
const model = (name: string) => displayModel(name) || "not noted";

/** 950, 16.1K, 2.3M. */
export function short(n: number): string {
  if (n >= 1e6) return `${(n / 1e6).toFixed(1)}M`;
  return n >= 1000 ? `${(n / 1000).toFixed(1)}K` : String(n);
}
export function share(part: number, whole: number): string {
  if (whole <= 0) return "";
  const percent = Math.round((part / whole) * 100);
  return percent === 0 && part > 0 ? "<1%" : `${percent}%`;
}

/** With a `+` when other calls in the sum have no known price. */
export function price(sum: Sum): string {
  if (sum.priced === 0) return sum.calls === 0 ? "" : "not told";
  const dollars = sum.cost === 0 ? "$0" : `$${sum.cost.toFixed(sum.cost < 0.01 ? 4 : 2)}`;
  return sum.priced < sum.calls ? `${dollars}+` : dollars;
}

const NOTHING = { calls: 0, input: 0, cached: 0, output: 0, priced: 0, cost: 0 };
function total(name: string, sums: readonly Sum[]): Sum {
  const add = (a: Sum, b: Sum): Sum => ({
    name,
    calls: a.calls + b.calls,
    input: a.input + b.input,
    cached: a.cached + b.cached,
    output: a.output + b.output,
    priced: a.priced + b.priced,
    cost: a.cost + b.cost,
  });
  return sums.reduce(add, { name, ...NOTHING });
}

/** Tables under each other keep their columns in line. */
const NAMES = 28;
const number = <T>(header: string, get: (row: T) => string): Column<T> => ({
  header,
  get,
  align: "right",
  min: 8,
});

function sums(title: string, rows: readonly Sum[], label = (name: string) => name): string {
  if (rows.length === 0) return "";
  const columns: Column<Sum>[] = [
    { header: title, get: (s) => label(s.name).padEnd(NAMES), flex: true, min: 14 },
    number("answers", (s) => s.calls.toLocaleString("en-US")),
    number("read", (s) => short(s.input)),
    number("from cache", (s) => share(s.cached, s.input)),
    number("written", (s) => short(s.output)),
    number("price", price),
  ];
  return renderTable(rows, columns).join("\n");
}

export function usageReport(found: Usage): string {
  const { chat, today, week, plan } = found;
  const rows = [total("Today", today.models), total("Last 7 days", week.models)];
  if (chat) rows.unshift(total("This chat", chat.models));
  const counted = rows[0]?.input ?? 0;
  const before = chat ? chat.ever.input - counted : 0;
  const notes = [
    before > 0
      ? `This chat read ${short(before)} more before Regent counted by day; its price isn't known.`
      : "",
    week.models.some((m) => m.priced > 0 && m.cost === 0)
      ? "$0: a free model, or your ChatGPT plan."
      : "",
    rows.some((r) => r.priced < r.calls)
      ? '"not told" and "+": that provider doesn\'t say what an answer cost.'
      : "",
    plan ? `What is left of your ChatGPT plan is only shown here: ${PLAN_PAGE}` : "",
  ];
  return [
    sums("Used", rows),
    sums("By model, 7 days", week.models, model),
    sums("By kind of work, 7 days", week.kinds, kind),
    week.days.length > 1 ? sums("By day", week.days) : "",
    notes.filter(Boolean).join("\n"),
  ]
    .filter(Boolean)
    .join("\n\n");
}

function ever(title: string, rows: readonly Ever[] = [], whole: number, label = kind): string {
  if (rows.length === 0) return "";
  const columns: Column<Ever>[] = [
    { header: title, get: (r) => label(r.name).padEnd(NAMES), flex: true, min: 14 },
    number("chats", (r) => r.sessions.toLocaleString("en-US")),
    number("read", (r) => short(r.input)),
    number("written", (r) => short(r.output)),
    number("share", (r) => share(r.input + r.output, whole)),
  ];
  return renderTable(rows, columns).join("\n");
}

export function insightsReport(i: Insights): string {
  const n = (v: number) => v.toLocaleString("en-US");
  const whole = i.input_tokens + i.output_tokens;
  const wrong = i.turns - i.turns_ok;
  const facts: [string, string][] = [
    ["Chats and jobs", n(i.sessions)],
    ["Messages", n(i.messages)],
    ["Questions", wrong > 0 ? `${n(i.turns)} (${n(wrong)} went wrong)` : n(i.turns)],
    ["Answers of a model", n(i.api_calls)],
    ["Tokens read", n(i.input_tokens)],
    ["Tokens written", n(i.output_tokens)],
  ];
  const tools = i.tools ?? [];
  return [
    facts.map(([name, value]) => `${name.padEnd(20)}${value}`).join("\n"),
    ever("By kind of work", i.kinds, whole),
    ever("By model", i.models, whole, model),
    ever("Biggest chats", i.chats, whole, (title) => title),
    tools.length === 0
      ? ""
      : renderTable(tools, [
          {
            header: "Tools used most",
            get: (t) => toolWords(t.name).padEnd(NAMES),
            flex: true,
            min: 14,
          },
          number("times", (t) => n(t.calls)),
        ]).join("\n"),
    "Today, the last 7 days and prices: regent usage, or /usage in a chat.",
  ]
    .filter(Boolean)
    .join("\n\n");
}
