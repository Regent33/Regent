'use client';
// Regent's shades on the chat box, standing just behind its top edge. When
// the conversation starts they crouch, hop, and dive behind the box, out of
// the way for the rest of it. A new chat brings them back: they peek over the
// edge, glance both ways, and pop up. (Stages in domain/shadesStage; motion
// in app/brand.css, none of it under reduced motion.)
import { useEffect, useState } from 'react';
import { nextStage, settle, type ShadesStage } from '@/features/chat/domain/shadesStage';
import { GlassShades } from '@/shared/ui/shades/GlassShades';

const MOVE: Partial<Record<ShadesStage, string>> = { rising: 'shades-rise', diving: 'shades-dive' };

export function ComposerShades({ fresh }: { fresh: boolean }) {
  // An empty chat greets you with them climbing out; a conversation hides them.
  const [stage, setStage] = useState<ShadesStage>(fresh ? 'rising' : 'gone');
  useEffect(() => setStage((s) => nextStage(s, fresh)), [fresh]);
  // No animation runs under reduced motion, so no animationend: settle at once.
  useEffect(() => {
    if (MOVE[stage] !== undefined && matchMedia('(prefers-reduced-motion: reduce)').matches) setStage(settle);
  }, [stage]);
  if (stage === 'gone') return null;
  return (
    <span
      className={`composer-shades pointer-events-none absolute right-16 transition-opacity duration-150 group-has-[[role=dialog]:not([data-closing])]/bar:opacity-0 bottom-[calc(100%-4px)] -z-10 ${MOVE[stage] ?? ''}`}
      onAnimationEnd={(e) => e.target === e.currentTarget && setStage(settle)}
    >
      <GlassShades px={3} sweep={stage === 'here' ? 'idle' : 'once'} replay={stage} />
    </span>
  );
}
