// A card on the board (`kanban.list`): what somebody wants done, who does it,
// how far it is, and what came of it. Pure.

/** The columns, in their order on the board. */
export const COLUMNS = ['todo', 'in_progress', 'in_review', 'blocked', 'done'] as const;
export type Column = (typeof COLUMNS)[number];

/** Regent himself, when he does a card and none of the agents. */
export const REGENT = 'regent';

export interface Card {
  readonly id: string;
  readonly title: string;
  readonly description: string;
  readonly status: Column;
  readonly assignee?: string;
  /** Seconds since 1970. */
  readonly updatedAt: number;
  /** Somebody started it: its agent works on it, or takes it next. */
  readonly started: boolean;
  readonly running: boolean;
  /** What the agent does at the moment. */
  readonly activity?: string;
  /** What you said when you sent it back. */
  readonly feedback?: string;
  readonly result?: string;
  readonly error?: string;
}

const text = (value: unknown): string | undefined => (typeof value === 'string' && value.trim() !== '' ? value : undefined);

/** `read_file menu.md` as a person would write it: "Read file menu.md". */
export function plainly(activity: string): string {
  const [tool = '', ...rest] = activity.split(' ');
  const words = tool.replaceAll('_', ' ');
  return [words.charAt(0).toUpperCase() + words.slice(1), ...rest].join(' ');
}

function readCard(raw: unknown): Card | undefined {
  const v = Object(raw) as Record<string, unknown>;
  const status = COLUMNS.find((column) => column === v.status);
  if (typeof v.id !== 'string' || typeof v.title !== 'string' || status === undefined) return undefined;
  return {
    id: v.id,
    title: v.title,
    status,
    description: text(v.description) ?? '',
    assignee: text(v.assignee),
    updatedAt: typeof v.updated_at === 'number' ? v.updated_at : 0,
    started: v.started === true,
    running: v.running === true,
    activity: typeof v.activity === 'string' && v.activity !== '' ? plainly(v.activity) : undefined,
    feedback: text(v.feedback),
    result: text(v.result),
    error: text(v.error),
  };
}

export const readCards = (raw: unknown): readonly Card[] =>
  (Array.isArray(raw) ? raw : []).map(readCard).filter((card): card is Card => card !== undefined);

/** One column's cards: waiting ones in the order they get done, the others with
 * the newest on top. */
export function inColumn(cards: readonly Card[], column: Column): readonly Card[] {
  const own = cards.filter((card) => card.status === column);
  return column === 'todo' ? own : own.sort((a, b) => b.updatedAt - a.updatedAt);
}

export type Step = readonly [method: string, params: Record<string, unknown>];

/** What the engine is asked for when a card is put into a column by hand. An
 * agent's card in "Working on it" means: do it now, once more if it was done. */
export function stepsTo(card: Card, column: Column): readonly Step[] {
  if (card.running || card.status === column) return [];
  const { id } = card;
  const move = (status: Column): Step => ['kanban.set_status', { id, status }];
  if (column === 'done' && card.status === 'in_review') return [['kanban.accept', { id }]];
  if (column !== 'in_progress' || card.assignee === undefined) return [move(column)];
  const start: Step = ['kanban.start', { id }];
  return card.status === 'todo' || card.status === 'blocked' ? [start] : [move('todo'), start];
}
