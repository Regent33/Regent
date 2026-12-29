import { expect, test } from "bun:test";
import { fmtTime } from "@shared/ui/time.ts";
import { type CronJob, cronLines } from "./cronList.ts";

const job = (more: Partial<CronJob>): CronJob => ({
  id: "job_1",
  name: "News",
  prompt: "Send me the news",
  enabled: true,
  next_run_at: 2_000_000,
  schedule: "daily 07:30",
  ...more,
});
const run = { id: "0f37-1", started_at: 1_000_000, ended_at: 1_000_060 };
const said = (more: Partial<CronJob>) => cronLines([job(more)]).join("\n");

test("a job says how often it runs and when next", () => {
  const text = said({});
  expect(text).toContain("daily 07:30");
  expect(text).toContain(fmtTime(2_000_000));
  expect(text).not.toContain("Last runs");
  expect(said({ enabled: false })).toContain(" off ");
  expect(said({ schedule: "@2000000" })).toContain(" once ");
});

test("a failed run says so, and why, on one line", () => {
  const text = said({ last_run: { ...run, state: "failed", error: "HTTP 402:\n  no credit" } });
  expect(text).toContain(`failed ${fmtTime(1_000_060)}: HTTP 402: no credit`);
});

test("a finished run says where its answer is", () => {
  const text = said({ last_run: { ...run, state: "done", error: null } });
  expect(text).toContain(`done ${fmtTime(1_000_060)}: regent jobs show 0f37-1`);
  expect(said({ last_run: { ...run, state: "running" } })).toContain("running since");
});
