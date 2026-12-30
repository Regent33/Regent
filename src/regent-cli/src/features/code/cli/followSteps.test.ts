import { expect, spyOn, test } from "bun:test";
import type { RpcNotification } from "@shared/kernel/contracts.ts";
import { followSteps } from "./followSteps.ts";

test("a run says each step, and which files it changed", () => {
  let tell = (_: RpcNotification) => {};
  const said: string[] = [];
  const quiet = spyOn(process.stderr, "write").mockImplementation(
    (text) => said.push(String(text)) > 0,
  );
  const steps = followSteps(
    {
      onNotification: (listen) => {
        tell = listen;
        return () => {};
      },
    },
    "C:/shop",
  );
  const patch = "*** Begin Patch\n*** Update File: src/b.ts\n@@\n-a\n+b\n+c\n*** End Patch";
  tell({
    method: "tool.start",
    params: { tool: "read_file", args_summary: '{"path":"README.md"}' },
  });
  tell({
    method: "tool.start",
    params: { tool: "apply_patch", args_detail: { kind: "patch", patch } },
  });
  expect([...steps.changed]).toEqual([]);
  tell({ method: "tool.complete", params: { tool: "apply_patch", is_error: false } });
  const lost = patch.replace("src/b.ts", "src/lost.ts");
  tell({
    method: "tool.start",
    params: { tool: "apply_patch", args_detail: { kind: "patch", patch: lost } },
  });
  tell({ method: "tool.complete", params: { tool: "apply_patch", is_error: true } });
  quiet.mockRestore();
  expect(said).toHaveLength(4);
  expect(said[0]).toContain("README.md");
  expect(said[1]).toContain("src/b.ts +2 −1");
  expect([...steps.changed]).toEqual(["src/b.ts"]);
});
