'use client';
// The picture, clip and sound servers on this computer, asked for by the deacon
// (`generation.local`), never by the webview. Nothing here starts one.
import { useCallback, useEffect, useState } from 'react';
import { deaconRead, isTauri } from '@/shared/infrastructure/rpc/client';

export interface GenerationServer {
  readonly provider: string;
  readonly base_url: string;
  readonly running: boolean;
  /** Its models, or the workflows saved for it. */
  readonly choices: readonly string[];
  readonly start: string;
}

/** `watch` is what was saved: an address may have moved one. */
export function useGenerationServers(watch: string) {
  const [servers, setServers] = useState<readonly GenerationServer[]>([]);
  const [asked, ask] = useState(0);
  useEffect(() => {
    if (!isTauri()) return;
    // An older engine can't say: the fields work without it.
    return deaconRead<readonly GenerationServer[]>('generation.local', {}, (r) =>
      setServers(r.ok && Array.isArray(r.value) ? r.value : []),
    );
  }, [asked, watch]);
  return { servers, refresh: useCallback(() => ask((n) => n + 1), []) };
}
