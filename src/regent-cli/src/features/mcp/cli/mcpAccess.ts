import { parseArgs } from "node:util";
import { err, ok, type Result } from "@shared/kernel/result.ts";

type Params = Record<string, unknown> & { name: string };
export function parseAccess(
  name: string,
  args: string[],
): Result<{ verb: "set"; params: Params }, string> {
  const usage = "Use --chat on|off, --allow-tool <tool> or --allow-all.";
  try {
    const { values } = parseArgs({
      args,
      allowPositionals: false,
      options: {
        chat: { type: "string", multiple: true },
        "allow-tool": { type: "string", multiple: true },
        "allow-all": { type: "boolean" },
      },
    });
    const tools = values["allow-tool"];
    const chat = values.chat?.[0];
    if (
      (values.chat && (values.chat.length !== 1 || !["on", "off"].includes(chat ?? ""))) ||
      (tools && (values["allow-all"] || tools.some((t) => !/^[a-zA-Z0-9_-]{1,61}$/.test(t)))) ||
      (!tools && !values["allow-all"] && !chat)
    )
      return err(usage);
    return ok({
      verb: "set",
      params: {
        name,
        ...(chat ? { allow_chat: chat === "on" } : {}),
        ...(tools || values["allow-all"] ? { allow_tools: tools ?? [] } : {}),
      },
    });
  } catch {
    return err(usage);
  }
}
