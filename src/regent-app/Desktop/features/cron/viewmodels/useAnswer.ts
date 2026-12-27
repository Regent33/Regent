'use client';
// The whole answer of one run (`job.get`), read when somebody opens it.
import { useEffect, useState } from 'react';
import { deaconRead } from '@/shared/infrastructure/rpc/client';

export interface Answer {
  readonly text?: string;
  readonly error?: string;
}

/** Undefined while it is on its way. */
export function useAnswer(runId: string): Answer | undefined {
  const [answer, setAnswer] = useState<Answer>();
  useEffect(
    () =>
      deaconRead<{ result?: string | null; error?: string | null }>('job.get', { id: runId }, (read) => {
        setAnswer(read.ok ? { text: read.value?.result?.trim() || undefined, error: read.value?.error ?? undefined } : { error: read.error.message });
      }),
    [runId],
  );
  return answer;
}
