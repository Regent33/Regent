// What the status line tells about the settings, kept true while the chat is open:
// `/auto on` here, or a switch in the App, changes it for this chat at once.
import { unattendedMarkers } from "@features/chat/domain/posture.ts";
import type { IRpcClient } from "@shared/kernel/contracts.ts";
import { useEffect, useState } from "react";

export interface Setting {
  /** How hard he thinks, when that was chosen: `Medium`. */
  readonly effort: string;
  readonly auto: boolean;
  /** Anything else that is less guarded than usual. Empty in the normal case. */
  readonly unguarded: readonly string[];
}

const AUTO = "auto-approve";

export function settingOf(config: unknown): Setting {
  const { model } = (config ?? {}) as { model?: { effort?: unknown; thinking?: unknown } };
  const effort = typeof model?.effort === "string" ? model.effort : "";
  const said = model?.thinking === false ? "no thinking" : effort === "default" ? "" : effort;
  const markers = unattendedMarkers(config, process.env);
  return {
    effort: said.charAt(0).toUpperCase() + said.slice(1),
    auto: markers.includes(AUTO),
    unguarded: markers.filter((marker) => marker !== AUTO),
  };
}

/** `lines`: how long the chat is. Every new line is a moment to look again. */
export function useSetting(client: IRpcClient, atStart: Setting, lines: number): Setting {
  const [setting, setSetting] = useState(atStart);
  useEffect(() => {
    if (lines === 0) return;
    let live = true;
    void client.call<unknown>("config.get", {}, 10_000).then((config) => {
      if (live && config.ok) setSetting(settingOf(config.value));
    });
    return () => {
      live = false;
    };
  }, [client, lines]);
  return setting;
}
