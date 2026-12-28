'use client';
// The sheet the pages stand on (see paper.ts for what the dots do).
import { useEffect, useRef, type ReactNode } from 'react';
import { useAppearance } from '@/shared/state/appearance';
import { layPaper } from './paper';

export function DotPaper({ className = '', children }: {
  className?: string;
  children: ReactNode;
}) {
  const sheet = useRef<HTMLDivElement>(null);
  const dots = useAppearance('dots');
  useEffect(() => {
    if (sheet.current === null) return undefined;
    const calm = matchMedia('(prefers-reduced-motion: reduce)').matches;
    return layPaper(sheet.current, calm || dots !== 'lively');
  }, [dots]);
  return (
    <div ref={sheet} data-paper className={`relative isolate overflow-hidden bg-paper ${className}`}>
      {children}
    </div>
  );
}
