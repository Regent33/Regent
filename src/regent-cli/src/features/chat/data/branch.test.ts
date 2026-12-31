import { expect, test } from "bun:test";
import { mkdirSync, mkdtempSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { branchOf } from "./branch.ts";

test("the branch, from a folder inside, from a worktree, and none outside", async () => {
  const at = mkdtempSync(join(tmpdir(), "branch-"));
  const own = join(at, "repo", ".git", "worktrees", "menu");
  for (const folder of [join(at, "repo", "src", "deep"), own, join(at, "menu")])
    mkdirSync(folder, { recursive: true });
  writeFileSync(join(at, "repo", ".git", "HEAD"), "ref: refs/heads/feature/wings\n");
  writeFileSync(join(own, "HEAD"), "ref: refs/heads/menu\n");
  writeFileSync(join(at, "menu", ".git"), `gitdir: ${own}\n`);
  expect(await branchOf(join(at, "repo", "src", "deep"))).toBe("feature/wings");
  expect(await branchOf(join(at, "menu"))).toBe("menu");
  writeFileSync(join(own, "HEAD"), "4728fab3c1\n");
  expect(await branchOf(join(at, "menu"))).toBe("");
});
