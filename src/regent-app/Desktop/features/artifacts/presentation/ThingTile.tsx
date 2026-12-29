'use client';
// One thing Regent made: its picture, or its sign on a plain card, over its name.
import { useRef } from 'react';
import { dayText } from '@/shared/utils/when';
import { useCover } from '@/features/artifacts/viewmodels/useCover';
import type { Thing } from '../domain/things';
import { kindText, signOf } from './kindSign';

export function ThingTile({ thing, onOpen }: { thing: Thing; onOpen: () => void }) {
  const tile = useRef<HTMLButtonElement>(null);
  const src = useCover(tile, thing.cover?.rel);
  const Sign = signOf(thing);
  const day = thing.madeAt === undefined ? undefined : dayText(new Date(thing.madeAt * 1000), new Date());
  return (
    <button ref={tile} type="button" className="group block w-full min-w-0 cursor-pointer text-left" onClick={onOpen}>
      {typeof src === 'string' ? (
        <img
          src={src}
          alt=""
          className="block max-h-105 w-full rounded-xl object-cover object-top shadow-[0_0_0_1px_var(--stroke-tertiary)] transition-[scale] duration-200 ease-[var(--ease-pop)] group-hover:scale-[1.012] motion-reduce:transition-none"
        />
      ) : (
        <span
          className={`card-paper grid aspect-[4/3] w-full place-items-center rounded-xl text-text-secondary transition-[scale] duration-200 ease-[var(--ease-pop)] group-hover:scale-[1.012] motion-reduce:transition-none ${
            src === null ? 'motion-safe:animate-pulse' : ''
          }`}
        >
          {src === undefined && <Sign className="size-9" strokeWidth={1.2} />}
        </span>
      )}
      <span className="on-paper mt-2.5 block">
        <b className="block truncate font-semibold text-text-primary" title={thing.title}>
          {thing.title}
        </b>
        <span className="block truncate text-[12.5px] text-text-tertiary">
          {[kindText(thing.kind), day].filter(Boolean).join(', ')}
        </span>
      </span>
    </button>
  );
}
