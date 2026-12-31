// A chat that is open here, while another engine works in it: a call has an engine of
// its own, and its events reach neither the App nor the terminal. They showed the steps
// only after a restart (owner, 2026-12-31). The stored chat is the same, so this asks
// for what came into it. Used by both.

export interface FollowedRow {
  readonly id?: number;
  readonly role?: string;
  readonly tool_calls?: readonly string[];
  readonly tool_call_details?: readonly { readonly result_summary?: string | null }[];
}

/** `session.history` with `after`: the chat's newest row, and the rows after that one.
 * No rows: nothing came since `seen`. */
export interface Followed<Row> {
  readonly tip?: unknown;
  readonly rows?: readonly Row[] | null;
}

export const FOLLOW_MS = 2000;
/** After the newest row there is: only its number is wanted. */
const NEWEST = Number.MAX_SAFE_INTEGER;

/** A step is told once, with how it went, so its answer is waited for. */
const waits = (row: FollowedRow | undefined): boolean =>
  row?.role === 'assistant' && (row.tool_call_details ?? []).some((call) => typeof call.result_summary !== 'string');

export function followChat<Row extends FollowedRow>(chat: {
  readonly read: (after: number, seen: number) => Promise<Followed<Row> | undefined>;
  /** This window's own turn runs: its events tell all of it. */
  readonly busy: () => boolean;
  readonly show: (rows: readonly Row[]) => void;
}) {
  let [shown, seen, mine, looking] = [0, 0, true, false];
  return {
    /** What stands in the chat now is on the screen: a turn of this window's. */
    own: () => {
      mine = true;
    },
    look: async (): Promise<void> => {
      if (looking || chat.busy()) return;
      looking = true;
      const took = mine;
      mine = false;
      const got = await chat.read(took ? NEWEST : shown, seen).catch(() => undefined);
      looking = false;
      if (typeof got?.tip !== 'number' || mine || chat.busy()) {
        mine ||= took;
        return;
      }
      if (took) {
        shown = seen = got.tip;
        return;
      }
      if (!Array.isArray(got.rows)) return;
      seen = got.tip;
      const rows: readonly Row[] = waits(got.rows.at(-1)) ? got.rows.slice(0, -1) : got.rows;
      if (rows.length === 0) return;
      shown = rows.length === got.rows.length ? got.tip : (rows.at(-1)?.id ?? shown);
      chat.show(rows);
    },
  };
}
