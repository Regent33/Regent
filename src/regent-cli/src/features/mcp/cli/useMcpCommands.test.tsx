import { expect, test } from "bun:test";
import { PassThrough } from "node:stream";
import { ownerHarness } from "@app/cli/ownerHarness.ts";
import { ok } from "@shared/kernel/result.ts";
import { render } from "ink";
import { useMcpCommands } from "./useMcpCommands.tsx";

async function until(check: () => boolean) {
  for (let i = 0; i < 100; i++) {
    if (check()) return;
    await Bun.sleep(10);
  }
  throw Error("TUI did not advance");
}

test("MCP management stays in the current Ink session with confirmation, masking and cancellation", async () => {
  const stdin = Object.assign(new PassThrough(), {
    isTTY: true,
    ref() {
      return this;
    },
    unref() {
      return this;
    },
    setRawMode() {
      return this;
    },
  });
  const stdout = Object.assign(new PassThrough(), { columns: 150, rows: 32, isTTY: true });
  let screen = "";
  stdout.on("data", (data) => {
    screen += data.toString();
  });
  const notes: string[] = [];
  const ack = ok({ name: "docs", ok: true });
  const r = ownerHarness({
    "mcp.list": ok({
      editable: true,
      vault: true,
      servers: [
        {
          name: "docs",
          url: "https://docs.example/mcp",
          transport: "http",
          revision: "v1",
          status: "disconnected",
          tools: [],
          allow_tools: [],
          allow_chat: false,
          enabled: false,
        },
      ],
      presets: [],
    }),
    "mcp.add": ack,
    "mcp.edit": ack,
    "mcp.remove": ack,
    "mcp.credential": ack,
  });
  await r.io.withClient("", async (client) => {
    let execute: ReturnType<typeof useMcpCommands>["run"] | undefined;
    // biome-ignore lint/correctness/noComponentHookFactories: rendered once, to reach the hook
    function Harness() {
      const managed = useMcpCommands(client, (s) => notes.push(s));
      execute = managed.run;
      return managed.view;
    }
    const ui = render(<Harness />, {
      stdout: stdout as unknown as NodeJS.WriteStream,
      stdin: stdin as unknown as NodeJS.ReadStream,
      patchConsole: false,
      exitOnCtrlC: false,
      interactive: true,
    });
    try {
      await until(() => !!execute);
      async function run(line: string, keys?: string[]) {
        screen = "";
        const before = notes.length;
        execute?.(line, true);
        if (keys) {
          await until(() => screen.includes("[y/N]"));
          for (const key of keys) {
            await Bun.sleep(45);
            stdin.write(key);
          }
        }
        await until(() => notes.length > before);
        return notes.at(-1);
      }
      expect(await run("mcp serve")).toContain("dedicated terminal");
      expect(r.calls).toHaveLength(0);
      expect(await run("mcp add docs --url https://docs.example/mcp")).toContain("Added");
      expect(await run("mcp show docs")).toContain("https://docs.example/mcp");
      expect(await run('regent mcp edit docs --url "https://new.example/mcp"', ["y"])).toContain(
        "Updated",
      );
      expect(await run("mcp credential docs", ["y", "synthetic-value", "\r"])).toContain("Saved");
      expect(screen + notes.join()).not.toContain("synthetic-value");
      expect(r.calls.at(-1)).toEqual([
        "mcp.credential",
        { name: "docs", revision: "v1", credential: { token: "synthetic-value" } },
      ]);
      await run("mcp delete docs", ["n"]);
      expect(r.calls.some(([method]) => method === "mcp.remove")).toBe(false);
      expect(await run("mcp remove docs", ["y"])).toContain("Removed");
      expect(r.calls.at(-1)).toEqual(["mcp.remove", { name: "docs", revision: "v1" }]);
    } finally {
      ui.unmount();
      ui.cleanup();
      stdin.destroy();
      stdout.destroy();
    }
    return 0;
  });
}, 8000);
