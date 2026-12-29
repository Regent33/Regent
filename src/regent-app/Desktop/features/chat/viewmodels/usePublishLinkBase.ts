'use client';
// Relative paths in chat (src/app.ts) resolve against this session's
// workspace, panel open or not, so they can be Ctrl+click links too.
import { useEffect } from 'react';
import { setLinkBase } from '@/shared/state/pathLinks';
import { useWorkspaceRoot } from '@/features/workspace/viewmodels/useWorkspace';

/** `epoch` bumps on a workspace rebind (same session id, new root). */
export function usePublishLinkBase(sessionId: string | undefined, epoch: number): void {
  const { root } = useWorkspaceRoot(sessionId, epoch);
  useEffect(() => {
    setLinkBase(root);
    return () => setLinkBase(undefined);
  }, [root]);
}
