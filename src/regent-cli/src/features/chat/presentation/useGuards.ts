// What the status line warns about, kept true while the chat is open: `/auto on`
// here, or the switch in the App, changes it for this chat at once.
import { unattendedMarkers } from "@features/chat/domain/posture.ts";
import type { IRpcClient } from "@shared/kernel/contracts.ts";
import { useEffect, useState } from "react";

/** `lines`: how long the chat is. Every new line is a moment to look again. */
export function useGuards(
  client: IRpcClient,
  atStart: readonly string[],
  lines: number,
): readonly string[] {
  const [guards, setGuards] = useState(atStart);
  useEffect(() => {
    if (lines === 0) return;
    let live = true;
    void client.call<unknown>("config.get", {}, 10_000).then((config) => {
      if (live && config.ok) setGuards(unattendedMarkers(config.value, process.env));
    });
    return () => {
      live = false;
    };
  }, [client, lines]);
  return guards;
}
