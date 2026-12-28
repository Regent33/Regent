import { afterEach, expect, spyOn, test } from "bun:test";
import { EXIT } from "@app/cli/exit.ts";
import { callCommand } from "./callCommand.ts";

const tty = process.stdout.isTTY;
const forced = process.env.REGENT_FORCE_TTY;
afterEach(() => {
  Object.defineProperty(process.stdout, "isTTY", { value: tty, configurable: true });
  if (forced === undefined) delete process.env.REGENT_FORCE_TTY;
  else process.env.REGENT_FORCE_TTY = forced;
});

/** What the command printed, on either stream. */
async function printed(args: string[]): Promise<{ code: number; text: string }> {
  let text = "";
  const keep = (chunk: unknown) => {
    text += String(chunk);
    return true;
  };
  const spies = [
    spyOn(process.stdout, "write").mockImplementation(keep as never),
    spyOn(process.stderr, "write").mockImplementation(keep as never),
  ];
  try {
    return { code: await callCommand("", args), text };
  } finally {
    for (const spy of spies) spy.mockRestore();
  }
}

test("the retired `call serve` names what to use instead", async () => {
  const { code, text } = await printed(["serve"]);
  expect(code).toBe(EXIT.usage);
  expect(text).toContain("`regent call`");
  expect(text).toContain("App");
});

test("the private link is never printed into a pipe", async () => {
  delete process.env.REGENT_FORCE_TTY;
  Object.defineProperty(process.stdout, "isTTY", { value: undefined, configurable: true });
  const { code, text } = await printed([]);
  expect(code).toBe(EXIT.usage);
  expect(text).toContain("needs a terminal");
  expect(text).not.toContain("/call");
});
