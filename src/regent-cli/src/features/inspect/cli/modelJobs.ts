// `regent model jobs [<job> <provider>/<model>|same]`: a model of its own for
// work behind a chat. The App has the same under Settings, Model.
import type { IRpcClient } from "@shared/kernel/contracts.ts";
import { style } from "@shared/ui/style.ts";
import type { ModelIo } from "./modelCommand.ts";

/** Each job with its setting. */
const JOBS = {
  summaries: ["model.summary", "shortens a chat that got too long. It is sent the whole chat"],
  agents: ["model.agents", "the agents he starts from a chat. Saved agents have their own"],
  learning: ["model.review", "looks back at chats and keeps what is worth it"],
  messaging: ["gateway.model", "your messaging apps"],
} as const;

type Job = keyof typeof JOBS;
const isJob = (word: string): word is Job => Object.hasOwn(JOBS, word);
const SAME = "the chat's model";
const USAGE = `usage: regent model jobs [${Object.keys(JOBS).join("|")} <provider>/<model>|same]`;

export async function jobsCommand(
  client: IRpcClient,
  [job, model, ...more]: string[],
  io: ModelIo,
): Promise<number> {
  if (job !== undefined) {
    if (!isJob(job) || !model || more.length) {
      io.error(USAGE);
      return 1;
    }
    const value = model === "same" ? null : model;
    const set = await client.call("config.set", { path: JOBS[job][0], value }, 30_000);
    if (!set.ok) {
      io.error(set.error.message);
      return 1;
    }
  }
  const config = await client.call<Record<string, Record<string, unknown>>>(
    "config.get",
    {},
    30_000,
  );
  if (!config.ok) {
    io.error(config.error.message);
    return 1;
  }
  for (const [name, [path, about]] of Object.entries(JOBS)) {
    if (job !== undefined && name !== job) continue;
    const [section = "", field = ""] = path.split(".");
    const own = config.value[section]?.[field];
    const now = typeof own === "string" && own.trim() ? own : SAME;
    io.line(`${name.padEnd(10)} ${now}\n${" ".repeat(11)}${style.grey(about)}`);
  }
  if (job === undefined) {
    io.line(style.grey("Change one: regent model jobs summaries <provider>/<model>, or same"));
    io.line(
      style.grey("Pictures and pointing: regent vision · several models at once: regent mom"),
    );
  }
  return 0;
}
