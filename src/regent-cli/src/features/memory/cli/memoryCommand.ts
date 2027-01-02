// `regent memory pending|approve|reject` — the human gate for long-term memory
// writes the agent proposes (security §10.2). Mirrors memory.go.
import { out, printError, printJson } from "@app/cli/runtime.ts";
import type { IRpcClient } from "@shared/kernel/contracts.ts";
import { style } from "@shared/ui/style.ts";

export async function memoryCommand(client: IRpcClient, args: string[]): Promise<number> {
  const json = args.includes("--json");
  const [sub, ...rest] = args.filter((a) => a !== "--json");

  if (sub === "approve") {
    const id = rest[0];
    if (!id) {
      printError("usage: regent memory approve <id>");
      return 1;
    }
    const res = await client.call<{ approved: boolean; to_look_up?: boolean }>(
      "memory.approve",
      { id },
      30_000,
    );
    if (!res.ok) {
      printError(res.error.message);
      return 1;
    }
    if (!res.value.approved) {
      printError("there is nothing waiting under that id (decided already, or too old)");
      return 1;
    }
    out(`${style.pass("✓")} saved`);
    if (res.value.to_look_up) {
      out(
        style.grey(
          "  Regent's short memory is full, so this one is kept where he looks things up.",
        ),
      );
    }
    return 0;
  }

  if (sub === "reject") {
    const id = rest[0];
    if (!id) {
      printError("usage: regent memory reject <id>");
      return 1;
    }
    const res = await client.call<{ removed: boolean }>("memory.reject", { id }, 30_000);
    if (!res.ok) {
      printError(res.error.message);
      return 1;
    }
    if (!res.value.removed) {
      printError("there is nothing waiting under that id");
      return 1;
    }
    out("rejected");
    return 0;
  }

  if (sub === "list") {
    const res = await client.call<
      Array<{ id: string; kind: string; name: string; content: string; pinned: boolean }>
    >("memory.list", { limit: 200 }, 30_000);
    if (!res.ok) {
      printError(res.error.message);
      return 1;
    }
    if (json) return printJson(res.value);
    if (res.value.length === 0) out(style.grey("nothing remembered yet"));
    for (const n of res.value) {
      // What was talked about has no end date either, but nobody pinned it.
      const pin = n.pinned && n.kind !== "episode" ? style.gold("📌") : "  ";
      out(
        `${pin} ${style.teal(n.id)}  ${style.grey(`[${n.kind === "project" ? n.name : n.kind}]`)}  ${n.content}`,
      );
    }
    return 0;
  }

  if (sub === "pin" || sub === "unpin") {
    const id = rest[0];
    if (!id) {
      printError(`usage: regent memory ${sub} <id>`);
      return 1;
    }
    const res = await client.call<{ found: boolean }>(`memory.${sub}`, { id }, 30_000);
    if (!res.ok) {
      printError(res.error.message);
      return 1;
    }
    if (!res.value.found) {
      printError("no such memory");
      return 1;
    }
    out(sub === "pin" ? "pinned" : "unpinned");
    return 0;
  }

  if (sub === "forget") {
    const id = rest[0];
    if (!id) {
      printError("usage: regent memory forget <id>");
      return 1;
    }
    const res = await client.call<{ forgotten: boolean }>("memory.forget", { id }, 30_000);
    if (!res.ok) {
      printError(res.error.message);
      return 1;
    }
    if (!res.value.forgotten) {
      printError("no such memory");
      return 1;
    }
    out("forgotten");
    return 0;
  }

  // Default: pending.
  const res = await client.call<
    Array<{ id: string; kind: string; provenance: string; trust: number; content: string }>
  >("memory.pending", {}, 30_000);
  if (!res.ok) {
    printError(res.error.message);
    return 1;
  }
  if (json) return printJson(res.value);
  if (res.value.length === 0) {
    out(style.grey("no memory writes awaiting approval"));
    return 0;
  }
  for (const w of res.value) {
    const meta = style.grey(`[${w.kind}/${w.provenance} trust ${w.trust.toFixed(1)}]`);
    out(`${style.teal(w.id)}  ${meta}  ${w.content}`);
    if (w.kind === "held") {
      out(style.grey("  may come from a page, an email or a screen Regent read"));
    }
  }
  return 0;
}
