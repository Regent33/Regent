// A card on the board as the deacon tells it, and what its state is called.
import { style } from "@shared/ui/style.ts";

export interface Task {
  readonly id: string;
  readonly title: string;
  readonly description: string;
  readonly status: string;
  readonly assignee: string | null;
  /** Somebody started it: its agent works on it, or takes it next. */
  readonly started?: boolean;
  readonly running?: boolean;
  readonly activity?: string | null;
  readonly feedback?: string | null;
  readonly result?: string | null;
  readonly error?: string | null;
}

export const COLUMNS = ["todo", "in_progress", "in_review", "blocked", "done"] as const;

const PAINT: Record<string, (s: string) => string> = {
  todo: style.grey,
  in_progress: style.teal,
  in_review: style.warn,
  blocked: style.fail,
  done: style.pass,
};

/** Colours `cell` by its status `key`: a padded cell keeps the right colour. */
export const paintStatus = (cell: string, key: string): string =>
  (PAINT[key] ?? ((x: string) => x))(cell);
