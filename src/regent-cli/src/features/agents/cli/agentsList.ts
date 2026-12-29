// `regent agents` list output (workers T8). "Agents" meant three things: these
// saved definitions, who you talk to (now a profile: `regent profile`) and the
// background workers `regent jobs` lists. The heading says which, MODEL says what an agent with no model of its own
// actually runs on, and a footer points at the full role (the ROLE column is
// cut to fit the terminal).
import { style } from "@shared/ui/style.ts";
import { renderTable } from "@shared/ui/table.ts";

export interface AgentRow {
  readonly name: string;
  readonly description: string;
  readonly model: string | null;
  readonly tools: string | null;
  /** How many notes it keeps, and how many wait for the owner's yes. */
  readonly notes?: { readonly kept: number; readonly waiting: number };
}

export function agentsListLines(
  agents: readonly AgentRow[],
  currentModel: string | undefined,
): string[] {
  const inherited = currentModel ? `(inherits ${currentModel})` : "(inherits the main model)";
  return [
    style.heading(`Agents, for the tasks on your board: ${agents.length}`),
    ...renderTable(agents, [
      { header: "NAME", get: (a) => a.name, paint: (c) => style.teal(c) },
      { header: "MODEL", get: (a) => a.model ?? inherited, paint: (c) => style.grey(c) },
      { header: "TOOLS", get: (a) => a.tools ?? "(all)", paint: (c) => style.grey(c) },
      {
        header: "NOTES",
        get: (a) => `${a.notes?.kept ?? 0}${a.notes?.waiting ? ` (${a.notes.waiting} new)` : ""}`,
        paint: (c) => style.grey(c),
      },
      { header: "ROLE", get: (a) => a.description, flex: true },
    ]),
    style.grey(
      "agents show <name> for the full role · agents memory <name> for its notes · who you talk to: regent profile list · background workers: regent jobs",
    ),
  ];
}
