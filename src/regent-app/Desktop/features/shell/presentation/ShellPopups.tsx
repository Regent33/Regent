'use client';
// Everything that floats over the window, and the keys that belong to it: "?"
// shows the shortcuts (not while typing), Escape closes what is open.
import { useEffect, useState } from 'react';
import { CloseGuard } from '@/features/jobs/presentation/CloseGuard';
import { BootFailureOverlay } from '@/features/shell/presentation/BootFailureOverlay';
import { CommandPalette } from '@/features/shell/presentation/CommandPalette';
import { KeybindPanel } from '@/features/shell/presentation/KeybindPanel';
import { OverlayHost } from '@/features/shell/presentation/OverlayHost';
import { SessionSwitcher } from '@/features/shell/presentation/SessionSwitcher';
import { useBootHealth } from '@/features/shell/viewmodels/useBootHealth';
import { usePalette } from '@/features/shell/viewmodels/usePalette';
import { useTurnCompletionNotify } from '@/shared/infrastructure/notify';
import { useBlockDevtoolsKeys } from '@/shared/state/devtoolsGuard';
import { useOverlayEsc } from '@/shared/state/overlays';
import { ContextMenuHost } from '@/shared/ui/contextMenu/ContextMenuHost';

/** Is this a place to type? A question mark belongs to the sentence there. */
function typing(target: EventTarget | null): boolean {
  if (!(target instanceof HTMLElement)) return false;
  return target.tagName === 'INPUT' || target.tagName === 'TEXTAREA' || target.isContentEditable;
}

export function ShellPopups() {
  const palette = usePalette();
  const boot = useBootHealth();
  const [keys, setKeys] = useState(false);
  useOverlayEsc();
  useTurnCompletionNotify();
  useBlockDevtoolsKeys();

  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      if (e.key === '?' && !typing(e.target) && !e.ctrlKey && !e.metaKey && !e.altKey) {
        e.preventDefault();
        setKeys((open) => !open);
      } else if (e.key === 'Escape') setKeys(false);
    };
    window.addEventListener('keydown', onKey);
    return () => window.removeEventListener('keydown', onKey);
  }, []);

  return (
    <>
      <CommandPalette palette={palette} />
      <SessionSwitcher />
      <OverlayHost />
      <CloseGuard />
      {keys && <KeybindPanel onClose={() => setKeys(false)} />}
      {boot.dead && <BootFailureOverlay message={boot.message} />}
      <ContextMenuHost />
    </>
  );
}
