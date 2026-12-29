// `regent model [list|set <id>|effort|thinking|fast|local [kind] [url]|fallback on|off|status|jobs]`, also
// `/model …` in the chat. The automatic-fallback switch writes through the same validated
// config.set as the App's Settings toggle; what it prints is read back from
// model.get, so it shows what routing will do, not what was asked.
import { out, printError } from "@app/cli/runtime.ts";
import type { IRpcClient } from "@shared/kernel/contracts.ts";
import { displayModel } from "@shared/ui/displayModel.ts";
import { style } from "@shared/ui/style.ts";
import { listServers, localCommand } from "./localServers.ts";
import { jobsCommand } from "./modelJobs.ts";
import { NONE_YET, nothingYet } from "./nothingYet.ts";

export interface ModelIo {
  line(s: string): void;
  error(s: string): void;
}

const defaultIo: ModelIo = { line: out, error: printError };
const FALLBACK_USAGE = "usage: regent model fallback on|off|status";
const LEVELS = ["default", "low", "medium", "high", "xhigh", "max", "ultra"];

const WITHOUT_THINKING = {
  stops: "This model answers without thinking.",
  least: "This model always thinks; Regent asks for the least.",
  unknown: "Regent can't tell if this model can stop thinking. It may still think.",
} as const;

const FAST_MODE = {
  yes: "Answers come from the provider's fast queue. They cost more.",
  tries: "OpenRouter picks the model's fast hosts when it has any. They cost more.",
  no: "This model has no fast mode, so nothing changes.",
} as const;

interface ModelGet {
  model: string;
  /** Whether it has a quicker queue. */
  fast_mode?: keyof typeof FAST_MODE;
  /** What the model does with thinking turned off. */
  without_thinking?: keyof typeof WITHOUT_THINKING;
  auto_fallback?: boolean;
  summary?: string;
}

async function fallbackCommand(client: IRpcClient, word: string, io: ModelIo): Promise<number> {
  if (!["on", "off", "status"].includes(word)) {
    io.error(FALLBACK_USAGE);
    return 1;
  }
  const written = word === "status" ? undefined : word === "on";
  if (written !== undefined) {
    const set = await client.call(
      "config.set",
      { path: "agents_defaults.auto_fallback", value: written },
      30_000,
    );
    if (!set.ok) {
      io.error(set.error.message);
      return 1;
    }
  }
  const res = await client.call<ModelGet>("model.get", {}, 30_000);
  if (!res.ok) {
    io.error(res.error.message);
    return 1;
  }
  // An older deacon, or no main model set, reports no switch: fall back to
  // what was just written, else the default (on).
  const on = res.value.auto_fallback ?? written ?? true;
  io.line(`automatic fallback: ${on ? "on" : "off"}`);
  if (res.value.summary) io.line(res.value.summary);
  return 0;
}

interface Config {
  model?: { effort?: string; thinking?: boolean; fast?: boolean };
  providers?: Record<string, unknown>;
}

/** Why `id` can't be the model, if it can't: it is on no list and names no
 * provider you have. A provider's own newer models are on no list either, so
 * `<provider>/<model>` always goes through. */
async function unknownModel(client: IRpcClient, id: string): Promise<string | undefined> {
  const [list, config] = await Promise.all([
    client.call<Array<{ id: string }>>("model.list", {}, 30_000),
    client.call<Config>("config.get", {}, 30_000),
  ]);
  if (!list.ok || !config.ok) return undefined;
  const names = Object.keys(config.value.providers ?? {});
  if (names.some((name) => id.startsWith(`${name}/`))) return undefined;
  const same = (m: { id: string }) => m.id === id || m.id.endsWith(`/${id}`);
  if (list.value.some(same)) return undefined;
  if (names.length === 0) return "there is no provider yet. `regent setup` adds one";
  return `there is no model '${id}' on your lists. \`regent model list\` shows them; for another one write its provider too, such as ${names[0]}/${id}`;
}

const ULTRA =
  "Ultra is the slowest and costs the most: Regent plans, shares big work between its agents and checks the result before it answers. How many agents work at once: regent swarm.";

/** `on`, `off` or `status` for a switch of the model, and the settings after it. */
async function modelSwitch(
  client: IRpcClient,
  name: "thinking" | "fast",
  rest: string[],
  io: ModelIo,
): Promise<NonNullable<Config["model"]> | undefined> {
  const word = (rest[0] ?? "status").toLowerCase();
  if (rest.length > 1 || !["on", "off", "status"].includes(word)) {
    io.error(`usage: regent model ${name} [on|off|status]`);
    return undefined;
  }
  if (word !== "status") {
    const params = { path: `model.${name}`, value: word === "on" };
    const set = await client.call("config.set", params, 30_000);
    if (!set.ok) {
      io.error(set.error.message);
      return undefined;
    }
  }
  const read = await client.call<Config>("config.get", {}, 30_000);
  if (read.ok) return read.value.model ?? {};
  io.error(read.error.message);
  return undefined;
}

async function fastCommand(client: IRpcClient, rest: string[], io: ModelIo): Promise<number> {
  const set = await modelSwitch(client, "fast", rest, io);
  if (set === undefined) return 1;
  io.line(`Fast mode: ${set.fast ? "on" : "off"}`);
  if (!set.fast) return 0;
  const model = await client.call<ModelGet>("model.get", {}, 30_000);
  io.line(FAST_MODE[(model.ok && model.value.fast_mode) || "no"]);
  return 0;
}

async function thinkingCommand(client: IRpcClient, rest: string[], io: ModelIo): Promise<number> {
  const set = await modelSwitch(client, "thinking", rest, io);
  if (set === undefined) return 1;
  // The deacon leaves it out while it is on.
  const { effort = "default", thinking = true } = set;
  io.line(`Thinking: ${thinking ? "on" : "off"}`);
  if (thinking) return 0;
  const model = await client.call<ModelGet>("model.get", {}, 30_000);
  io.line(WITHOUT_THINKING[(model.ok && model.value.without_thinking) || "unknown"]);
  if (effort !== "default") io.line(style.grey(`Your effort (${effort}) is kept for later.`));
  return 0;
}

export async function modelCommand(
  client: IRpcClient,
  args: string[],
  io: ModelIo = defaultIo,
): Promise<number> {
  const [sub, ...rest] = args;

  if (sub === "effort") {
    const value = (rest[0] ?? "status").toLowerCase();
    if (rest.length > 1 || ![...LEVELS, "status"].includes(value)) {
      io.error(`usage: regent model effort [${LEVELS.join("|")}|status]`);
      return 1;
    }
    if (value !== "status") {
      const write = await client.call("config.set", { path: "model.effort", value }, 30_000);
      if (!write.ok) {
        io.error(write.error.message);
        return 1;
      }
    }
    const read = await client.call<Config>("config.get", {}, 30_000);
    if (!read.ok) {
      io.error(read.error.message);
      return 1;
    }
    const { effort = "default", thinking } = read.value.model ?? {};
    const waits = thinking === false && effort !== "default" ? " (waiting: thinking is off)" : "";
    io.line(`Reasoning effort: ${effort}${waits}`);
    if (effort === "ultra" && !waits) io.line(style.grey(ULTRA));
    return 0;
  }

  if (sub === "thinking") return thinkingCommand(client, rest, io);
  if (sub === "fast") return fastCommand(client, rest, io);

  if (sub === "fallback") return fallbackCommand(client, (rest[0] ?? "status").toLowerCase(), io);
  if (sub === "local") return localCommand(client, rest, io);
  if (sub === "jobs") return jobsCommand(client, rest, io);

  if (sub === "list") {
    const res = await client.call<Array<{ id: string; display_name: string; current: boolean }>>(
      "model.list",
      {},
      30_000,
    );
    if (!res.ok) {
      io.error(res.error.message);
      return 1;
    }
    // The id stays whole: it is what `regent model set` takes.
    for (const m of res.value) {
      const marker = m.current ? style.teal("*") : " ";
      io.line(`${marker} ${m.id.padEnd(20)} ${style.grey(displayModel(m.display_name))}`);
    }
    // Servers you run show here even before they are added (llama.cpp & co.).
    await listServers(client, io);
    return 0;
  }

  if (sub === "set") {
    const id = rest[0];
    if (!id) {
      io.error("usage: regent model set <model-id>");
      return 1;
    }
    if (!rest.includes("--force")) {
      const why = await unknownModel(client, id);
      if (why !== undefined) {
        io.error(why);
        return 1;
      }
    }
    const res = await client.call<{ model: string; note: string }>(
      "model.set",
      { model: id },
      30_000,
    );
    if (!res.ok) {
      io.error(res.error.message);
      return 1;
    }
    io.line(`model set to ${style.value(displayModel(res.value.model))}`);
    io.line(style.grey(`(${res.value.note})`));
    return 0;
  }

  const res = await client.call<ModelGet>("model.get", {}, 30_000);
  if (!res.ok) {
    io.error(res.error.message);
    return 1;
  }
  io.line((await nothingYet(client)) ? NONE_YET : displayModel(res.value.model));
  return 0;
}
