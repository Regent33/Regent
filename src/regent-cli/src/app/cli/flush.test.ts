// What a command prints must arrive whole, however slowly it is read. A pipe
// holds 64 KB on Linux, and the CLI used to exit while the rest was still
// waiting: over half of the larger documents Regent made there were lost.
import { expect, test } from "bun:test";
import { join } from "node:path";

const main = join(import.meta.dir, "../../main.tsx");
const color = "336699";
const theme = {
  ...{ background: color, text: color, accent: color, muted: color },
  ...{ coverBackground: color, coverText: color, titleFont: "Arial", bodyFont: "Arial" },
};
const slides = Array.from({ length: 12 }, () => ({ layout: "cover", title: "Cover" }));
const job = { kind: "pptx", deck: { theme, slides } };

// Windows writes to a pipe in one go, and has no `sh` of its own.
test.skipIf(process.platform === "win32")(
  "a slow reader gets all of a large answer",
  () => {
    const run = Bun.spawnSync(
      ["sh", "-c", '"$0" run "$1" __render | (sleep 2; cat)', process.execPath, main],
      { stdin: new TextEncoder().encode(JSON.stringify(job)) },
    );
    const answer = run.stdout.toString();
    expect(answer).toEndWith('"}');
    expect(answer.length).toBeGreaterThan(100_000);
  },
  30_000,
);
