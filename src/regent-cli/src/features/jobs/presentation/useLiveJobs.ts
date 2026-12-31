// The background jobs at work right now. `job.started` and `job.finished` reach every
// chat, but a call's jobs run in another engine: so the list is asked every few seconds.
import type { ChatPort } from "@features/chat/domain/chatPort.ts";
import { type LiveJob, liveFromList } from "@features/jobs/domain/liveJobs.ts";
import { useEffect, useState } from "react";

const same = (a: readonly LiveJob[], b: readonly LiveJob[]) =>
  a.length === b.length && a.every((job, i) => job.id === b[i]?.id && job.step === b[i]?.step);

export function useLiveJobs(port: ChatPort): readonly LiveJob[] {
  const [live, setLive] = useState<readonly LiveJob[]>([]);
  useEffect(() => {
    let alive = true;
    const look = () =>
      void port.unreportedJobs().then((res) => {
        if (!alive || !res.ok || !Array.isArray(res.value)) return;
        const now = liveFromList(res.value);
        setLive((before) => (same(before, now) ? before : now));
      });
    const unsub = port.onEvent(({ method }) => {
      if (method === "job.started" || method === "job.finished") look();
    });
    look();
    const timer = setInterval(look, 3000);
    return () => {
      alive = false;
      clearInterval(timer);
      unsub();
    };
  }, [port]);
  return live;
}
