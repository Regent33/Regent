// Has a card done and stays with it: what its agent does, then what came of it.
// The agent works in this command's own Regent (or in one that is already open),
// so leaving early would end its work: Ctrl+C stops the card properly instead.
import { out, printError } from "@app/cli/runtime.ts";
import type { Task } from "@features/kanban/domain/task.ts";
import type { IRpcClient } from "@shared/kernel/contracts.ts";
import { style } from "@shared/ui/style.ts";
import { inTerminal } from "@shared/utils/inTerminal.ts";

const LOOK_EVERY_MS = 700;
/** A free agent takes its task at once; one that hasn't by now is busy. */
const BUSY_AFTER_LOOKS = 5;

export interface CardIo {
  line(s: string): void;
  error(s: string): void;
  wait(ms: number): Promise<void>;
  /** Calls `stop` when the person wants out; returns what takes it back. */
  onQuit(stop: () => void): () => void;
}

export const terminal: CardIo = {
  line: out,
  error: printError,
  wait: (ms) => new Promise((done) => setTimeout(done, ms)),
  onQuit: (stop) => {
    process.on("SIGINT", stop);
    return () => process.off("SIGINT", stop);
  },
};

/** Whether its agent still works on it, or takes it next. */
const goesOn = (card: Task) => card.running === true || card.started === true;

/** The end of a run: the result, and the two things to do with it. */
function report(card: Task, io: CardIo): number {
  io.line("");
  if (card.status === "blocked" || !card.result) {
    io.error(inTerminal(card.error ?? "it ended without a result"));
    io.line(style.grey(`try again: regent kanban start ${card.id}`));
    return 1;
  }
  io.line(card.result);
  io.line("");
  if (card.status !== "done") {
    io.line(style.grey(`good: regent kanban accept ${card.id}`));
    io.line(style.grey(`not yet: regent kanban back ${card.id} "what should be different"`));
  }
  return 0;
}

export async function followCard(client: IRpcClient, id: string, io: CardIo): Promise<number> {
  let stopping = false;
  const settled = io.onQuit(() => {
    if (stopping) return;
    stopping = true;
    io.line(style.grey("stopping…"));
    void client.call("kanban.stop", { id }, 15_000);
  });
  let said = "";
  try {
    for (let looks = 1; ; looks++) {
      const read = await client.call<Task>("kanban.show", { id }, 15_000);
      if (!read.ok) {
        io.error(read.error.message);
        return 1;
      }
      const card = read.value;
      if (!goesOn(card) && card.status !== "in_progress") {
        if (stopping) {
          io.line(style.grey(`stopped. It is still on the board: ${id}`));
          return 1;
        }
        return report(card, io);
      }
      const now = card.running
        ? (card.activity ?? "starting")
        : looks > BUSY_AFTER_LOOKS
          ? `${card.assignee ?? "Regent"} is still busy with another task`
          : said;
      if (now !== said) io.line(style.grey(`  · ${now}`));
      said = now;
      await io.wait(LOOK_EVERY_MS);
    }
  } finally {
    settled();
  }
}

/** Starts a waiting card, then stays with it. */
export async function startCard(
  client: IRpcClient,
  id: string,
  io: CardIo = terminal,
): Promise<number> {
  const started = await client.call<{ ok: boolean }>("kanban.start", { id }, 15_000);
  if (!started.ok || !started.value.ok) {
    io.error(
      started.ok
        ? `${id} can't be started: only a waiting or blocked task can`
        : started.error.message,
    );
    return 1;
  }
  return followCard(client, id, io);
}
