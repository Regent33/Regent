'use client';
// What only a chat's transcript can do: run its code blocks, each in a small
// terminal of its own under the block, in this chat's folder, and show the files
// an answer made.
import { type ReactNode, Suspense, lazy, useMemo } from 'react';
import { isTauri } from '@/shared/infrastructure/rpc/client';
import { MadeView } from '@/shared/ui/madeView';
import { RunCode, type RunnerProps } from '@/shared/ui/markdown/runCode';
import { MadeFiles } from '@/features/artifacts/presentation/MadeFiles';

const RunTerminal = lazy(() => import('@/features/workspace/presentation/RunTerminal'));

export function RunInChat({ sessionId, ready, children }: {
  sessionId: string | undefined;
  /** Nothing is being written right now. */
  ready: boolean;
  children: ReactNode;
}) {
  const Runner = useMemo(
    () =>
      function Runner(props: RunnerProps) {
        return (
          <Suspense fallback={<div className="h-56" />}>
            <RunTerminal sessionId={sessionId} {...props} />
          </Suspense>
        );
      },
    [sessionId],
  );
  const running = useMemo(() => (isTauri() ? { Runner, ready } : undefined), [Runner, ready]);
  return (
    <MadeView value={MadeFiles}>
      <RunCode value={running}>{children}</RunCode>
    </MadeView>
  );
}
