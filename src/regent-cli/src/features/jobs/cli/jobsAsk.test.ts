import { expect, test } from "bun:test";
import { stateLabel } from "@features/jobs/cli/jobsAsk.ts";
import { jobsCommand } from "@features/jobs/cli/jobsCommand.ts";
import type { IRpcClient } from "@shared/kernel/contracts.ts";

/** A deacon that agrees to everything and keeps what it was asked. */
function deacon(requested = true) {
  const asked: [string, unknown][] = [];
  const client = {
    call: async (method: string, params: unknown) => {
      asked.push([method, params]);
      return { ok: true, value: { requested, note: "noted" } };
    },
  } as unknown as IRpcClient;
  return { asked, client };
}

test("steer sends everything after the id as one message", async () => {
  const { asked, client } = deacon();
  const code = await jobsCommand(client, ["steer", "job-1", "also", "check", "French"]);
  expect(code).toBe(0);
  expect(asked).toEqual([["job.steer", { id: "job-1", text: "also check French" }]]);
});

test("pause, resume and cancel name the job; a job that ended is not a success", async () => {
  const { asked, client } = deacon();
  for (const verb of ["pause", "resume", "cancel"]) await jobsCommand(client, [verb, "job-1"]);
  expect(asked.map(([method]) => method)).toEqual(["job.pause", "job.resume", "job.cancel"]);
  expect(await jobsCommand(deacon(false).client, ["pause", "job-1"])).toBe(1);
});

test("without an id or a message nothing is sent", async () => {
  const { asked, client } = deacon();
  expect(await jobsCommand(client, ["pause"])).toBe(1);
  expect(await jobsCommand(client, ["steer", "job-1", " "])).toBe(1);
  expect(asked).toEqual([]);
});

test("the state column says paused only once the worker holds still", () => {
  const job = { state: "running", pause_requested: true };
  expect(stateLabel(job)).toBe("running (pausing)");
  expect(stateLabel({ ...job, paused: true })).toBe("paused");
  expect(stateLabel({ ...job, paused: true, cancel_requested: true })).toBe("running (cancelling)");
  expect(stateLabel({ state: "running" })).toBe("running");
});

test("auto sets the owner's switch, says what holds then, and takes no other word", async () => {
  const asked: [string, unknown][] = [];
  const client = {
    call: async (method: string, params: unknown) => {
      asked.push([method, params]);
      return { ok: true, value: { tools: { jobs_go_on: true } } };
    },
  } as unknown as IRpcClient;
  expect(await jobsCommand(client, ["auto", "on"])).toBe(0);
  expect(asked).toEqual([
    ["config.set", { path: "tools.jobs_go_on", value: true }],
    ["config.get", {}],
  ]);
  asked.length = 0;
  expect(await jobsCommand(client, ["auto"])).toBe(0);
  expect(asked).toEqual([["config.get", {}]]);
  expect(await jobsCommand(client, ["auto", "maybe"])).toBe(1);
});
