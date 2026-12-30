import { expect, test } from "bun:test";
import { liveFromList, statusLabel, trackJobs } from "@features/jobs/domain/liveJobs.ts";

// The status line says "⟳ 1 job" while one runs: a start adds it, the end of
// the job removes it, and anything else leaves the set alone.
test("job.started and job.finished move the live count", () => {
  let live = trackJobs(new Set(), "job.started", { job_id: "job-1" });
  expect(live.size).toBe(1);
  const same = trackJobs(live, "message.delta", { text: "x" });
  expect(same).toBe(live);
  live = trackJobs(live, "job.finished", { job_id: "job-1", state: "cancelled" });
  expect(live.size).toBe(0);
});

test("the list seeds only live jobs", () => {
  const live = liveFromList([
    { id: "a", state: "running" },
    { id: "b", state: "queued" },
    { id: "c", state: "inconclusive" },
  ]);
  expect([...live].sort()).toEqual(["a", "b"]);
});

test("the label is empty with nothing running, and counts otherwise", () => {
  expect(statusLabel(0)).toBe("");
  expect(statusLabel(1)).toBe("⟳ 1 job");
  expect(statusLabel(2)).toBe("⟳ 2 jobs");
});
