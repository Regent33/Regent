import { expect, test } from "bun:test";
import { agentsListLines } from "@features/agents/cli/agentsList.ts";

const strip = (s: string) =>
  s.replace(new RegExp(`${String.fromCharCode(27)}\\[[0-9;]*m`, "g"), "");

// Workers T8: "agents" meant three things, and MODEL printed "—" when an agent
// simply uses the main model.
test("the list names saved agents, shows the inherited model and the show hint", () => {
  const lines = agentsListLines(
    [
      { name: "Planner", description: "Plans the work", model: null, tools: null },
      { name: "Coder", description: "Writes code", model: "glm-5.3", tools: "terminal" },
    ],
    "glm-5.3-flash",
  ).map(strip);
  const text = lines.join("\n");
  expect(lines[0]).toContain("Agents, for the tasks on your board");
  expect(text).toContain("(inherits glm-5.3-flash)");
  expect(text).toContain("glm-5.3 ");
  expect(lines[lines.length - 1]).toContain("agents show <name> for the full role");
});
