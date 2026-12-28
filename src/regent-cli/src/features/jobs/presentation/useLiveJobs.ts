// How many background jobs are running, for the chat status line (workers
// T3). Seeded from `job.list`, then moved by `job.started` / `job.finished`,
// which carry no session id and so reach every chat.
import type { ChatPort } from "@features/chat/domain/chatPort.ts";
import { liveFromList, trackJobs } from "@features/jobs/domain/liveJobs.ts";
import { useEffect, useState } from "react";

export function useLiveJobCount(port: ChatPort): number {
  const [live, setLive] = useState<ReadonlySet<string>>(() => new Set());
  useEffect(() => {
    let alive = true;
    const unsub = port.onEvent((event) => {
      setLive((prev) => trackJobs(prev, event.method, event.params));
    });
    void port.unreportedJobs().then((res) => {
      if (!alive || !res.ok || !Array.isArray(res.value)) return;
      const seeded = liveFromList(res.value);
      setLive((prev) => new Set([...prev, ...seeded]));
    });
    return () => {
      alive = false;
      unsub();
    };
  }, [port]);
  return live.size;
}
