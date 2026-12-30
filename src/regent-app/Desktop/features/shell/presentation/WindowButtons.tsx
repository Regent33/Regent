'use client';
// Full screen, minimize, maximize and close: the window has no title bar of its
// own. Shown only in the real App (after mount, so the first paint matches
// everywhere).
import { useEffect, useState } from 'react';
import { t } from '@/shared/i18n/t';
import { windowControls } from '@/shared/infrastructure/window/controls';
import { toggleFullScreen, useAppFull } from '@/shared/state/fullScreen';
import { CloseIcon, CollapseIcon, ExpandIcon, MinusIcon, SquareIcon } from '@/shared/ui/icons';
import { ShellButton } from '@/features/shell/presentation/ShellButton';

export function WindowButtons() {
  const s = t().shell.titlebar;
  const [native, setNative] = useState(false);
  const full = useAppFull();
  useEffect(() => setNative(windowControls.available()), []);
  if (!native) return null;
  const sizing = full ? s.exitFullScreen : s.fullScreen;
  return (
    <span className="ml-1 flex self-center">
      <ShellButton label={sizing} hint={`${sizing} (F11)`} className="w-9" onClick={toggleFullScreen}>
        {full ? <CollapseIcon className="size-4" /> : <ExpandIcon className="size-4" />}
      </ShellButton>
      <ShellButton label={s.minimize} className="w-9" onClick={windowControls.minimize}>
        <MinusIcon className="size-3.5" />
      </ShellButton>
      {!full && (
        <ShellButton label={s.maximize} className="w-9" onClick={windowControls.toggleMaximize}>
          <SquareIcon className="size-3" />
        </ShellButton>
      )}
      <ShellButton label={s.close} className="window-close w-9" onClick={windowControls.close}>
        <CloseIcon className="size-3.5" />
      </ShellButton>
    </span>
  );
}
