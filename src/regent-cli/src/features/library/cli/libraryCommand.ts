// `regent library add|list|show|check`: the owner's second brain. A file or link
// goes in, a model turns it into linked pages, and nothing is sent before the
// owner has seen the size and said yes.
import { resolve } from "node:path";
import { EXIT } from "@app/cli/exit.ts";
import { engineError, type OwnerIo, ownerIo, terminalText } from "@app/cli/ownerIo.ts";

/** `library.add`: the price, what was added, or the name it already has. */
interface Reply {
  already?: string;
  name: string;
  bytes: number;
  reads: number;
  writes: number;
  model: string;
  source: string;
  pages: string[];
  read: number;
  wrote: number;
}

interface Listed {
  folder: string;
  pages: string[];
  sources: string[];
}

/** `library.check`: what it found, or with `deep` the price. */
interface Checked {
  findings: { pages: string[]; text: string }[];
  reads: number;
  writes: number;
  model: string;
  read: number;
  wrote: number;
}

// The engine gives a model 10 minutes; answer after it does, not before.
const MODEL_WAIT_MS = 11 * 60_000;
const USAGE =
  "Use regent library add <file or link> [--yes], list, show <page>, or check [--deep [--yes]].";
const n = (v: number): string => v.toLocaleString("en-US");
const names = (list: readonly string[]): string => list.map(terminalText).join(", ");
const cost = (p: { reads: number; writes: number }): string =>
  `about ${n(p.reads)} tokens to read and up to ${n(p.writes)} to write`;
const used = (p: { read: number; wrote: number }): string =>
  `Used ${n(p.read)} tokens to read and ${n(p.wrote)} to write.`;

export async function libraryCommand(
  profile: string,
  args: readonly string[],
  io: OwnerIo = ownerIo,
): Promise<number> {
  const [verb = "list", ...rest] = args;
  const deep = verb === "check" && rest.includes("--deep");
  const yes = (verb === "add" || deep) && rest.includes("--yes");
  const words = rest.filter((word) => !(yes && word === "--yes") && !(deep && word === "--deep"));
  const [first = ""] = words;
  const known =
    ((verb === "list" || verb === "check") && words.length === 0) ||
    (verb === "add" && words.length === 1 && !first.startsWith("-")) ||
    (verb === "show" && words.length > 0 && !first.startsWith("-"));
  if (!known) {
    io.error(USAGE);
    return EXIT.usage;
  }
  if (verb === "add") return add(profile, first, yes, io);
  if (verb === "check") return check(profile, deep, yes, io);
  return io.withClient(profile, async (client) => {
    if (verb === "show") {
      const page = await client.call<{ text: string }>("library.show", { page: words.join(" ") });
      if (!page.ok) {
        io.error(engineError(page.error));
        return EXIT.failure;
      }
      for (const line of page.value.text.trimEnd().split("\n")) io.line(terminalText(line));
      return EXIT.ok;
    }
    const listed = await client.call<Listed>("library.list", {});
    if (!listed.ok) {
      io.error(engineError(listed.error));
      return EXIT.failure;
    }
    const { folder, pages, sources } = listed.value;
    io.line(`Library: ${terminalText(folder)} (open it as a vault in Obsidian)`);
    io.line(`Pages (${pages.length}): ${names(pages) || "none yet"}`);
    io.line(`Sources (${sources.length}): ${names(sources) || "none yet"}`);
    return EXIT.ok;
  });
}

function add(profile: string, from: string, yes: boolean, io: OwnerIo): Promise<number> {
  // The engine runs in another folder, so a file goes to it by its full path.
  const path = /^https?:\/\//i.test(from) ? from : resolve(from);
  return io.withClient(profile, async (client) => {
    const price = await client.call<Reply>("library.add", { path });
    if (!price.ok) {
      io.error(engineError(price.error));
      return EXIT.failure;
    }
    const { already, name, bytes, model } = price.value;
    if (already !== undefined) {
      io.line(`Already in the Library: ${terminalText(already)}`);
      return EXIT.ok;
    }
    const size = bytes < 1024 ? `${bytes} bytes` : `${(bytes / 1024).toFixed(1)} KB`;
    io.line(`${terminalText(name)}: ${size}, ${cost(price.value)}.`);
    if (!yes && !(await io.ask(`Send it to ${terminalText(model)} to make pages?`))) {
      io.error("Nothing was sent or added. Answer y in a terminal, or add --yes.");
      return EXIT.failure;
    }
    const done = await client.call<Reply>("library.add", { path, yes: true }, MODEL_WAIT_MS);
    if (!done.ok) {
      io.error(engineError(done.error));
      return EXIT.failure;
    }
    const { source, pages } = done.value;
    io.line(`Added ${terminalText(source)}. Pages: ${names(pages)}`);
    io.line(used(done.value));
    return EXIT.ok;
  });
}

function check(profile: string, deep: boolean, yes: boolean, io: OwnerIo): Promise<number> {
  return io.withClient(profile, async (client) => {
    const ask = async (params: Record<string, unknown>, wait?: number): Promise<Checked | null> => {
      const reply = await client.call<Checked>("library.check", params, wait);
      if (reply.ok) return reply.value;
      io.error(engineError(reply.error));
      return null;
    };
    const show = (found: Checked, none: string): void => {
      for (const { pages, text } of found.findings) {
        io.line(`${names(pages)}: ${terminalText(text)}`);
      }
      if (found.findings.length === 0) io.line(none);
    };
    const free = await ask({});
    if (free === null) return EXIT.failure;
    show(free, "No broken links, lost sources or pages nothing links to.");
    if (!deep) {
      io.line("To have the model look for contradictions too: regent library check --deep");
      return EXIT.ok;
    }
    const price = await ask({ deep: true });
    if (price === null) return EXIT.failure;
    io.line(`Looking for contradictions takes ${cost(price)}.`);
    if (!yes && !(await io.ask(`Have ${terminalText(price.model)} compare the pages?`))) {
      io.error("Nothing was sent. Answer y in a terminal, or add --yes.");
      return EXIT.failure;
    }
    const compared = await ask({ deep: true, yes: true }, MODEL_WAIT_MS);
    if (compared === null) return EXIT.failure;
    show(compared, "The model found no contradictions.");
    io.line(used(compared));
    return EXIT.ok;
  });
}
