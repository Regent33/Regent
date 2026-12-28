import { expect, test } from "bun:test";
import { jobDetailLines } from "@features/jobs/cli/jobsShow.ts";

// `regent jobs show <id>` prints the whole row with the FULL id: the model
// shortened ids in its replies, and a short id was the only one people had.
test("show prints the full id, origin, progress and what the job produced", () => {
  const lines = jobDetailLines({
    id: "job-0f37482853441ac7-6afefa3d-0",
    kind: "background",
    label: "build the quiz",
    state: "inconclusive",
    step: 41,
    last_activity: "terminal npm run build",
    session_id: "sess_4622",
    parent_session_id: "sess_794a",
    workspace: "D:/auf-quiz",
    created_at: 1_700_000_000,
    updated_at: 1_700_001_740,
    result: "Built it.",
    error: null,
    artifacts: ["D:/auf-quiz/frontend/src/play.tsx"],
  }).join("\n");
  for (const want of [
    "job-0f37482853441ac7-6afefa3d-0",
    "build the quiz",
    "inconclusive",
    "41",
    "terminal npm run build",
    "sess_4622",
    "sess_794a",
    "D:/auf-quiz",
    "D:/auf-quiz/frontend/src/play.tsx",
    "Built it.",
  ]) {
    expect(lines).toContain(want);
  }
});
