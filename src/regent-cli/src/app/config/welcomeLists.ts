// What the welcome shows of what Regent can do, in plain words and the useful ones
// first. A test holds it against the skills and commands that there are.

/** A group's name, then `[what the engine calls it, what it is called here]`. */
export type Group = readonly [string, readonly (readonly [string, string])[]];

const same = (names: string) => names.split(" ").map((name) => [name, name] as const);

export const SKILLS: readonly Group[] = [
  [
    "make",
    same("3d-modeling create documents ffmpeg diagrams sketch design-taste-frontend humanizer"),
  ],
  [
    "code",
    same(
      "writing-plans test-driven-development code-reviewer systematic-debugging security-audit " +
        "github-pr-workflow brainstorming executing-plans verification-before-completion spike " +
        "using-git-worktrees requesting-code-review receiving-code-review ponytail writing-skills " +
        "finishing-a-development-branch subagent-driven-development dispatching-parallel-agents " +
        "secure-code-guardian reverse-engineer-anything using-superpowers",
    ),
  ],
  ["find out", same("research arxiv maps career-ops")],
];

export const TOOLS: readonly Group[] = [
  [
    "files",
    [
      ["read_file", "read"],
      ["search_files", "find"],
      ["file_edit", "change"],
      ["create_document", "create a document"],
    ],
  ],
  [
    "computer",
    [
      ["computer_use", "use the screen"],
      ["control_app", "control an app"],
      ["terminal", "terminal"],
    ],
  ],
  [
    "web",
    [
      ["web_search", "search"],
      ["web_fetch", "read a page"],
      ["image_generation", "pictures"],
      ["play", "play"],
    ],
  ],
];

export const COMMANDS: readonly Group[] = [
  ["chat", same("/new /resume /stop /btw /steer /goal /context /compact /undo")],
  ["work", same("/plan /jobs /kanban /agents /swarm /diff")],
  ["settings", same("/model /keys /config /soul /voice")],
];

export type Row = readonly [string, readonly string[]];

/** The groups with what is there of each. With `own`, what no group knows comes last,
 * under that name: the skills somebody made or added. */
export function present(groups: readonly Group[], names: readonly string[], own?: string): Row[] {
  const has = new Set(names);
  const known = new Set(groups.flatMap(([, items]) => items.map(([name]) => name)));
  const rows = groups.map(
    ([name, items]): Row => [name, items.filter(([n]) => has.has(n)).map(([, word]) => word)],
  );
  if (own) rows.push([own, names.filter((name) => !known.has(name))]);
  return rows.filter(([, items]) => items.length > 0);
}
