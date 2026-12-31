// The last chats, to go on with one of them right from the welcome.
import type { JobRow } from "@features/jobs/domain/liveJobs.ts";
import { type Chat, listChats, nameOf, withWords } from "@features/sessions/data/chats.ts";
import type { IRpcClient } from "@shared/kernel/contracts.ts";
import { ago } from "@shared/ui/time.ts";

export interface GoOn {
  readonly id: string;
  readonly name: string;
  /** `stopped at step 95, 2 hours ago`. */
  readonly when: string;
}

const MOST = 3;
/** A job that ended without its work being done. */
const STOPPED = new Set(["failed", "interrupted", "timed_out"]);

type Job = JobRow & { readonly parent_session_id?: string | null };

export async function goOnWith(client: IRpcClient, now = Date.now()): Promise<readonly GoOn[]> {
  const [chats, jobs] = await Promise.all([
    listChats(client, MOST + 1),
    client.call<Job[]>("job.list", { all: true }, 10_000),
  ]);
  if (!chats.ok || !Array.isArray(chats.value)) return [];
  const last = chats.value.filter((chat) => chat.message_count > 0).slice(0, MOST);
  const rows = jobs.ok && Array.isArray(jobs.value) ? jobs.value : [];
  const newest = (chat: Chat) =>
    rows
      .filter((job) => job.parent_session_id === chat.session_id)
      .sort((a, b) => (b.created_at ?? 0) - (a.created_at ?? 0))[0];
  return (await withWords(client, last)).map((chat) => {
    const job = newest(chat);
    const stopped = job && STOPPED.has(job.state ?? "") ? `stopped at step ${job.step ?? 0}, ` : "";
    const when = ago(chat.last_activity_at ?? chat.started_at, now);
    return { id: chat.session_id, name: nameOf(chat), when: `${stopped}${when}` };
  });
}
