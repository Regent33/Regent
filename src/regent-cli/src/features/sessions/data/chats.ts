// The chats there are, for `regent sessions`, `--continue`, `/resume` and `ask`.
import { idOf, type Named } from "@app/cli/pick.ts";
import { preview } from "@features/chat/domain/history.ts";
import type { IRpcClient, RpcFailure } from "@shared/kernel/contracts.ts";
import type { Result } from "@shared/kernel/result.ts";

export interface Chat {
  readonly session_id: string;
  readonly source: string;
  readonly model: string | null;
  readonly message_count: number;
  readonly started_at: number;
  readonly last_activity_at?: number;
  readonly title?: string | null;
  /** What a chat without a title began with. */
  readonly first_words?: string;
}

/** The newest first. Without `all`, only those a person had: Regent's own
 * reviews and background work are chats to the engine too. */
export function listChats(
  client: IRpcClient,
  limit: number,
  all = false,
): Promise<Result<Chat[], RpcFailure>> {
  return client.call<Chat[]>("session.list", { limit, user_facing: !all }, 30_000);
}

/** The chat you had last, if you had one. */
export async function latestChat(client: IRpcClient): Promise<string | undefined> {
  const newest = await listChats(client, 1);
  return newest.ok ? newest.value[0]?.session_id : undefined;
}

/** The same chats, each with something to know it by.
 * ponytail: reads a whole chat for each one without a title, and most have
 * one. If that gets slow, the engine can send the words with the list. */
export async function withWords(client: IRpcClient, chats: readonly Chat[]): Promise<Chat[]> {
  const words = async (chat: Chat): Promise<Chat> => {
    if (chat.title) return chat;
    const said = await client.call<Array<{ role: string; text: string }>>(
      "session.history",
      { session_id: chat.session_id },
      10_000,
    );
    const rows = said.ok && Array.isArray(said.value) ? said.value : [];
    const first = rows.find((row) => row.role === "user")?.text ?? "";
    return first.trim() ? { ...chat, first_words: preview(first) } : chat;
  };
  return Promise.all(chats.map(words));
}

export const nameOf = (chat: Chat): string => chat.title || chat.first_words || "(no words yet)";

export const asNamed = (chats: readonly Chat[]): Named[] =>
  chats.map((chat) => ({ id: chat.session_id, name: chat.title }));

/** The whole id for what was typed; undefined when it can mean several. */
export async function chatId(client: IRpcClient, typed: string): Promise<string | undefined> {
  const chats = await listChats(client, 1000, true);
  return chats.ok ? idOf(asNamed(chats.value), typed) : typed;
}

/** Ids long enough to tell these chats apart. */
export function shortIds(chats: readonly Chat[]): Map<string, string> {
  const ids = chats.map((chat) => chat.session_id);
  let length = 13; // sess_ and eight letters
  while (new Set(ids.map((id) => id.slice(0, length))).size < new Set(ids).size) length += 4;
  return new Map(ids.map((id) => [id, id.slice(0, length)]));
}
