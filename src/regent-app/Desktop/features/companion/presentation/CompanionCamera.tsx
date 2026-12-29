'use client';
import { useEffect, useRef, useState } from 'react';
import { createButlerCamera, type ButlerCamera, type CameraSnapshot } from '@/features/butler/data/butlerCamera';
import { cameraNotice } from '@/features/butler/viewmodels/cameraNotice';
import { openEngine } from '@/features/companion/data/look';
import { t } from '@/shared/i18n/t';
import { CameraBlackIcon, CameraIcon, CameraOffIcon } from '@/shared/ui/icons';

const off: CameraSnapshot = { state: 'off', device: '', busy: false };

/** What the camera is doing, in words; the id says which case it is. */
export interface CameraNotice {
  readonly id: 'opening' | 'problem' | 'on';
  readonly text: string;
}

/** The popup never inherits Butler's camera setting. Unmounting on Esc
 * also cancels an in-flight permission prompt or engine start. */
export function CompanionCamera({ onNotice }: { onNotice: (notice: CameraNotice | undefined) => void }) {
  const [camera, setCamera] = useState(off);
  const controller = useRef<ButlerCamera | null>(null);
  const opening = useRef<AbortController | null>(null);
  useEffect(() => () => {
    opening.current?.abort();
    controller.current?.dispose();
    controller.current = null;
  }, []);
  const toggle = async () => {
    if (controller.current) return controller.current.toggle();
    if (opening.current) return;
    const pending = new AbortController();
    opening.current = pending;
    setCamera({ ...off, busy: true });
    try {
      if (!(await openEngine())) throw new Error('session');
      if (pending.signal.aborted) return;
      controller.current = createButlerCamera(new MediaStream(), setCamera, undefined, true, () => {});
    } catch {
      if (!pending.signal.aborted) setCamera({ ...off, error: 'open' });
    } finally {
      if (opening.current === pending) opening.current = null;
    }
  };
  const s = t().butler;
  const notice = cameraNotice(camera, s);
  useEffect(() => {
    const words = s.companion;
    if (camera.busy) onNotice({ id: 'opening', text: words.openingCamera });
    else if (notice) onNotice({ id: 'problem', text: notice });
    else onNotice(camera.state === 'on' ? { id: 'on', text: words.cameraOn(camera.device) } : undefined);
    return () => onNotice(undefined);
  }, [camera.busy, camera.state, camera.device, notice, onNotice, s]);
  const active = camera.state !== 'off';
  const Icon = camera.state === 'black' ? CameraBlackIcon : active ? CameraIcon : CameraOffIcon;
  return (
    <button
      type="button"
      aria-label={s.cameraName}
      title={notice ?? (active ? s.cameraOff : s.cameraOn)}
      aria-pressed={active}
      disabled={camera.busy}
      onPointerDown={(e) => e.stopPropagation()}
      onClick={() => void toggle()}
      className={`grid size-7 shrink-0 place-items-center rounded-full disabled:opacity-50 ${
        notice ? 'bg-red-500 text-white' : active ? 'bg-emerald-300 text-black' : 'bg-white/10 text-white hover:bg-white/20'
      }`}
    >
      <Icon className="size-4" />
      {notice && <span className="sr-only" role="status">{notice}</span>}
    </button>
  );
}
