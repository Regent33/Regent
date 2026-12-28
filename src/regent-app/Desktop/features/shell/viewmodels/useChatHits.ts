// What was said in which chat: the engine is asked a moment after the last key.
import { useEffect, useState } from 'react';
import { deaconRequest, isTauri } from '@/shared/infrastructure/rpc/client';

const WAIT_MS = 120;
/** One letter is in every chat. */
const LEAST = 2;
const NONE: ReadonlyMap<string, string> = new Map();

/** Chat id → the best thing said in it, best chat first. The last finds stay
 * until the next ones are there, so the list doesn't blink while typing. */
export function useChatHits(query: string): ReadonlyMap<string, string> {
  const words = query.trim();
  const [hits, setHits] = useState(NONE);
  useEffect(() => {
    if (words.length < LEAST || !isTauri()) {
      setHits(NONE);
      return undefined;
    }
    let current = true;
    const timer = setTimeout(() => {
      void deaconRequest<{ session_id: string; snippet: string }[]>('session.search', { query: words, limit: 50, user_facing: true }).then((r) => {
        if (!current) return;
        setHits(r.ok && Array.isArray(r.value) ? new Map(r.value.map((h) => [h.session_id, h.snippet])) : NONE);
      });
    }, WAIT_MS);
    return () => {
      current = false;
      clearTimeout(timer);
    };
  }, [words]);
  return hits;
}
