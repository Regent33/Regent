'use client';
// The picture of a tile, asked for once the tile comes near the window, and kept.
import { type RefObject, useEffect, useState } from 'react';
import { deaconRequest } from '@/shared/infrastructure/rpc/client';

/** ponytail: kept until Regent closes. Drop the oldest if walls grow past a few hundred pictures. */
const covers = new Map<string, Promise<string | undefined>>();

async function load(rel: string): Promise<string | undefined> {
  const got = await deaconRequest<{ mime?: string; data_base64?: string }>('artifacts.get', { path: rel });
  if (!got.ok || typeof got.value?.data_base64 !== 'string') return undefined;
  return `data:${got.value.mime ?? 'image/png'};base64,${got.value.data_base64}`;
}

/** The picture's address; `null` while it is on its way, undefined when there is none. */
export function useCover(tile: RefObject<HTMLElement | null>, rel: string | undefined): string | null | undefined {
  const [src, setSrc] = useState<string | null | undefined>(rel === undefined ? undefined : null);
  useEffect(() => {
    if (rel === undefined || tile.current === null) return undefined;
    let alive = true;
    const near = new IntersectionObserver(([entry]) => {
      if (!entry!.isIntersecting) return;
      near.disconnect();
      const cover = covers.get(rel) ?? load(rel);
      covers.set(rel, cover);
      void cover.then((got) => alive && setSrc(got));
    }, { rootMargin: '400px' });
    near.observe(tile.current);
    return () => {
      alive = false;
      near.disconnect();
    };
  }, [tile, rel]);
  return src;
}
