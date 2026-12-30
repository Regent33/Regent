'use client';
// Something this chat wants to remember that may not be the owner's own words
// (he had just read a page, a document, the screen), just above the composer.
// They waited in Settings alone, where nobody saw them.
import { useMemoryPending } from '@/shared/state/useMemoryPending';
import { KeepCard } from '@/shared/ui/KeepCard';

export function KeepThis({ sessionId }: { sessionId: string | undefined }) {
  const { pending, refused, approve, reject } = useMemoryPending();
  // One at a time: the next one follows the answer.
  const save = sessionId === undefined ? undefined : pending.find((one) => one.sessionId === sessionId);
  if (save === undefined) return null;
  return (
    <div className="mx-auto mb-2 w-full max-w-192 px-6" aria-live="polite">
      <div className="glass-bar rounded-2xl">
        <KeepCard key={save.id} content={save.content} refused={refused} onAnswer={(yes) => (yes ? approve : reject)(save.id)} />
      </div>
    </div>
  );
}
