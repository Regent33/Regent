'use client';
// Butler's camera switch, in the bar of the call. A toggle with a fixed name
// ("Camera") whose state is aria-pressed. Three looks, none carried by colour
// alone: off (struck-through camera), on (filled with pearl) and
// black (lens struck through; the button then opens the camera list instead of
// toggling, so it is a menu button, not a toggle). A camera that would not
// open, or stopped, raises the same list with the reason. A polite live region
// that is always mounted says what changed.
import { useCallback, useEffect, useRef, useState } from 'react';
import { t } from '@/shared/i18n/t';
import { CallButton } from '@/features/butler/presentation/CallButton';
import { CameraBlackIcon, CameraIcon, CameraOffIcon } from '@/shared/ui/icons';
import { CameraList } from '@/features/butler/presentation/CameraList';
import { cameraNotice } from '@/features/butler/viewmodels/cameraNotice';
import { useDismiss } from '@/features/butler/viewmodels/useDismiss';
import type { CameraView } from '@/features/butler/viewmodels/useCameraControl';

const ICON = { off: CameraOffIcon, on: CameraIcon, black: CameraBlackIcon } as const;
const TONE = { off: 'plain', on: 'on', black: 'bad' } as const;

export function CameraButton({
  camera,
  onToggle,
  onPick,
}: {
  camera: CameraView;
  onToggle: () => void;
  onPick: (deviceId: string) => void;
}) {
  const s = t().butler;
  const { state, busy } = camera;
  const notice = cameraNotice(camera, s);
  const [listOpen, setListOpen] = useState(false);
  const [byOwner, setByOwner] = useState(false);
  const wrap = useRef<HTMLDivElement>(null);
  // A new problem raises the list (without taking focus); recovering puts it away.
  useEffect(() => {
    setListOpen(notice !== undefined);
    setByOwner(false);
  }, [notice]);
  const close = useCallback(() => setListOpen(false), []);
  const opener = useCallback(() => wrap.current?.querySelector<HTMLElement>(':scope > button'), []);
  useDismiss(listOpen, wrap, close, opener);

  // Black is a menu button: pressing it opens the list, it does not toggle.
  const menuButton = state === 'black';
  const Icon = ICON[state];
  const action = state === 'off' ? s.cameraOn : s.cameraOff;

  const open = () => {
    setListOpen((was) => !was);
    setByOwner(true);
  };
  return (
    <div ref={wrap} className="relative">
      {listOpen && notice !== undefined && (
        <CameraList
          message={notice}
          current={camera.device}
          focusOnOpen={byOwner}
          canTurnOff={menuButton}
          onPick={onPick}
          onOff={onToggle}
        />
      )}
      <CallButton
        tone={TONE[state]}
        aria-label={s.cameraName}
        aria-pressed={menuButton ? undefined : state === 'on'}
        aria-haspopup={menuButton ? 'menu' : undefined}
        aria-expanded={menuButton ? listOpen : undefined}
        aria-busy={busy || undefined}
        title={menuButton ? (notice ?? action) : action}
        onClick={menuButton ? open : onToggle}
      >
        <Icon />
      </CallButton>
      <span role="status" aria-live="polite" className="sr-only">
        {notice ?? (state === 'on' ? s.cameraStateOn : s.cameraStateOff)}
      </span>
    </div>
  );
}
