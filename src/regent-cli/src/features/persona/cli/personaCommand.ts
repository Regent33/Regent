// `regent soul` / `regent about` — view or edit the agent persona (soul) and
// the user profile (about). Stable facets hold identity, preferences, habits,
// constraints, and goals; transient/world facts belong in memory.
import { askOnTerminal } from "@app/cli/askOnTerminal.ts";
import { out, printError } from "@app/cli/runtime.ts";
import type { IRpcClient } from "@shared/kernel/contracts.ts";
import { style } from "@shared/ui/style.ts";
import { getKey, keyAction } from "./personaActions.ts";

type Kind = "soul" | "about";

// Slug → heading. Must match regent-store ABOUT_SECTIONS.
const SECTIONS: ReadonlyArray<readonly [string, string]> = [
  ["identity", "Identity"],
  ["preferences", "Preferences"],
  ["habits", "Habits"],
  ["constraints", "Constraints"],
  ["goals", "Goals"],
];
const isSection = (s: string | undefined): boolean => SECTIONS.some(([slug]) => slug === s);

const LABEL: Record<Kind, string> = {
  soul: "soul (character)",
  about: "about you",
};

const HELP = (kind: Kind): string =>
  kind === "about"
    ? 'facets: identity · preferences · habits · constraints · goals. Like this: regent about <facet> <set|add|edit|clear> "<text>"'
    : 'verbs: regent soul <set|add|edit|clear> "<text>"';

/** `regent profile` — view the whole persona (soul) + user profile (about). */
export async function personaShowAll(client: IRpcClient): Promise<number> {
  const soul = await getKey(client, "soul");
  if (soul === null) return 1;
  out(style.heading(LABEL.soul));
  out(soul.trim() || style.grey("(empty)"));
  out("");
  if ((await showProfile(client)) !== 0) return 1;
  out(style.grey(`\n${HELP("soul")}   (or /soul, /about in chat)`));
  out(style.grey("This is the profile in use. All of them, as on the App's Profiles page:"));
  out(style.grey("  regent profile list | create | switch | rename | delete | picture"));
  return 0;
}

/** Print the full `about` profile: legacy note (if any) + the five facets. */
async function showProfile(client: IRpcClient): Promise<number> {
  out(style.heading(LABEL.about));
  const legacy = await getKey(client, "about");
  if (legacy === null) return 1;
  if (legacy.trim()) out(legacy.trim());
  let any = legacy.trim().length > 0;
  for (const [slug, heading] of SECTIONS) {
    const value = await getKey(client, `about.${slug}`);
    if (value === null) return 1;
    if (value.trim()) {
      out(style.teal(`  ${heading}`));
      out(`    ${value.trim().replace(/\n/g, "\n    ")}`);
      any = true;
    }
  }
  if (!any) out(style.grey("(empty)"));
  return 0;
}

/** All of it. Only the first part went, and the rest was still told to the model. */
async function clearProfile(client: IRpcClient): Promise<number> {
  const gone: string[] = [];
  for (const [key, name] of [
    ["about", "your note"],
    ...SECTIONS.map(([slug, name]) => [`about.${slug}`, name.toLowerCase()]),
  ] as const) {
    const value = await getKey(client, key as string);
    if (value === null) return 1;
    if (!value.trim()) continue;
    const res = await client.call("persona.set", { key, content: "" }, 15_000);
    if (!res.ok) {
      printError(res.error.message);
      return 1;
    }
    gone.push(name as string);
  }
  if (gone.length === 0) out(style.grey("there was nothing about you"));
  else out(`${style.pass("✓")} about you cleared: ${gone.join(", ")}. New chats start without it`);
  return 0;
}

/** There is no way back from it. `--yes` is for a script. */
async function sure(kind: Kind, ask: (question: string) => Promise<string>): Promise<boolean> {
  const what = kind === "soul" ? "The character you gave him goes" : "What you wrote here goes";
  if (/^y(es)?$/i.test((await ask(`${what} for good. Clear it (y/N)? `)).trim())) return true;
  printError("nothing was cleared. Without a terminal, add --yes");
  return false;
}

export async function personaCommand(
  client: IRpcClient,
  kind: Kind,
  args: string[],
  ask: (question: string) => Promise<string> = askOnTerminal,
): Promise<number> {
  const verb = isSection(args[0]) ? args[1] : args[0];
  const clears = verb === "clear" || verb === "delete";
  if (clears && !args.includes("--yes") && !(await sure(kind, ask))) return 1;
  if (kind === "about") {
    if (isSection(args[0])) {
      const [slug, ...rest] = args;
      const heading = SECTIONS.find(([section]) => section === slug)?.[1] ?? slug;
      return keyAction(client, `about.${slug}`, `about: ${heading}`, rest);
    }
    if (args.length === 0 || args[0] === "show") {
      const code = await showProfile(client);
      if (code === 0) out(style.grey(`\n  ${HELP("about")}`));
      return code;
    }
    if (args[0] === "clear" || args[0] === "delete") return clearProfile(client);
    if (["set", "edit"].includes(args[0] ?? "")) {
      return keyAction(client, "about", LABEL.about, args);
    }
    printError(`unknown facet '${args[0]}'`);
    out(style.grey("  facets: identity · preferences · habits · constraints · goals"));
    return 1;
  }
  return keyAction(client, "soul", LABEL.soul, args);
}
