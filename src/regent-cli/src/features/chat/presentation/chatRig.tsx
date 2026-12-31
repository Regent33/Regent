// The real chat view on a pretend terminal and a pretend engine, for tests.
import { PassThrough } from "node:stream";
import { createRpcChatAdapter } from "@features/chat/data/rpcChatAdapter.ts";
import { ChatView } from "@features/chat/presentation/ChatView.tsx";
import type { GoOn } from "@features/sessions/data/goOn.ts";
import type { IRpcClient, RpcNotification } from "@shared/kernel/contracts.ts";
import { render } from "ink";
import type { ReactElement } from "react";

const ESC = String.fromCharCode(27);
const CODES = new RegExp(`${ESC}\\[[0-9;?]*[A-Za-z]`, "g");
export const KEY = {
  esc: ESC,
  ctrlC: String.fromCharCode(3),
  enter: "\r",
  down: `${ESC}[B`,
  up: `${ESC}[A`,
  left: `${ESC}[D`,
  right: `${ESC}[C`,
  ctrlD: String.fromCharCode(4),
};

type Answer = (params: Record<string, unknown>) => unknown;

/** `answers`: what the engine gives back per method; the rest get `{}`. */
export function chatRig(
  answers: Record<string, Answer> = {},
  onResume = (_: string) => {},
  recent: readonly GoOn[] = [],
) {
  return rigOf(answers, (client) => (
    <ChatView
      client={client}
      port={createRpcChatAdapter(client, "s1")}
      sessionId="s1"
      before={[]}
      model="mine/m1"
      cwd="."
      home="."
      skills={[]}
      tools={[]}
      setting={{ effort: "", auto: false, unguarded: [] }}
      recent={recent}
      branch=""
      onResume={onResume}
      onNew={() => {}}
    />
  ));
}

/** The same around any screen. */
export function rigOf(
  answers: Record<string, Answer>,
  screenOf: (client: IRpcClient) => ReactElement,
) {
  const calls: Array<[string, Record<string, unknown>]> = [];
  const heard = new Set<(n: RpcNotification) => void>();
  const client = {
    call: async (method: string, params: Record<string, unknown> = {}) => {
      calls.push([method, params]);
      const value = await (answers[method] ?? (() => ({})))(params);
      return value instanceof Error
        ? { ok: false, error: { kind: "rpc", message: value.message, code: -32000 } }
        : { ok: true, value };
    },
    onNotification: (handler: (n: RpcNotification) => void) => {
      heard.add(handler);
      return () => heard.delete(handler);
    },
    close: async () => {},
  } as unknown as IRpcClient;
  const me = () => stdin;
  const stdin: PassThrough = Object.assign(new PassThrough(), { isTTY: true });
  Object.assign(stdin, { ref: me, unref: me, setRawMode: me });
  const stdout = Object.assign(new PassThrough(), { columns: 100, rows: 60, isTTY: true });
  let screen = "";
  stdout.on("data", (data) => {
    screen += data.toString();
  });
  let left = false;
  const ui = render(screenOf(client), {
    stdout: stdout as unknown as NodeJS.WriteStream,
    stdin: stdin as unknown as NodeJS.ReadStream,
    patchConsole: false,
    exitOnCtrlC: false,
    interactive: true,
  });
  void ui.waitUntilExit().then(() => {
    left = true;
  });
  return {
    calls,
    asked: (method: string) => calls.filter(([m]) => m === method).length,
    left: () => left,
    /** What was drawn since the last look. */
    look: () => {
      const now = screen.replace(CODES, "");
      screen = "";
      return now;
    },
    say: (method: string, params: Record<string, unknown> = {}) => {
      for (const handler of heard) handler({ method, params: { session_id: "s1", ...params } });
    },
    /** Types keys one by one, with time for each to be read (a lone Esc waits a moment). */
    press: async (...keys: string[]) => {
      for (const key of keys) {
        stdin.write(key);
        await Bun.sleep(60);
      }
    },
    end: () => {
      ui.unmount();
      ui.cleanup();
      stdin.destroy();
      stdout.destroy();
    },
  };
}
