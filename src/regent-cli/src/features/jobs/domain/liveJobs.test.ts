import { expect, test } from "bun:test";
import { liveFromList, progress } from "@features/jobs/domain/liveJobs.ts";

test("only jobs at work are shown, each with how far it is", () => {
  const live = liveFromList([
    { id: "a", state: "running", label: "Render the glide", step: 12, created_at: 1000 },
    { id: "b", state: "queued", label: "" },
    { id: "c", state: "finished", label: "Done one" },
    { state: "running" },
  ]);
  expect(live.map((job) => job.label)).toEqual(["Render the glide", "a job"]);
  const [first, waiting] = live;
  if (!first || !waiting) throw new Error("missing");
  expect(progress(first, 1_270_000)).toBe("job, step 12, 4 min");
  expect(progress(first, 8_300_000)).toBe("job, step 12, 2 h 1 min");
  expect(progress(waiting, 1_270_000)).toBe("job");
});
