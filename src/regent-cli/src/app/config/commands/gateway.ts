// Regent in your messaging apps. Split from `ops.ts` (file-size rule).
import type { CommandSpec } from "@app/config/commandSpec.ts";

export const GATEWAY_COMMANDS: readonly CommandSpec[] = [
  {
    name: "gateway",
    group: "gateway",
    summary: "reach Regent from Telegram, Slack and other chat apps",
    usage: [
      "regent gateway setup <platform> [--key NAME] --token-stdin",
      "regent gateway check <platform>  (saved fields only, no network)",
      "regent gateway start|stop|status",
      "regent gateway enable|disable  (when you sign in to this computer)",
      "regent gateway model [<provider>/<model>|same]  (what the chats answer with)",
    ],
    flags: [
      { name: "token-stdin", type: "boolean", doc: "read one field from a pipe" },
      { name: "key", type: "string", doc: "platform field to save, listed by check" },
      { name: "allowed-users", type: "string", doc: "comma-separated Telegram operator IDs" },
      { name: "no-start", type: "boolean", doc: "save without starting Telegram" },
    ],
    seeAlso: ["auth"],
  },
  {
    name: "auth",
    group: "gateway",
    summary: "who may write to Regent from there",
    subcommands: [
      ["status", "who may, and who is a guest"],
      ["operator <user>", "let somebody use Regent as you do"],
      ["revoke <user>", "take it back"],
    ],
    examples: ["regent auth operator telegram:12345"],
    seeAlso: ["gateway"],
  },
];
