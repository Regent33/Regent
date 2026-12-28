'use client';
// The camera list that opens above the camera button when the camera needs a
// word: the same devices Settings → Voice offers, one click to swap. It is a
// menu: focus goes in when the owner opens it (one item is the Tab stop, the
// rest are reached by arrows), and Escape or a press outside closes it
// (CameraButton owns that; Escape also returns focus to the button).
import { useEffect, useRef, useState, type KeyboardEvent } from 'react';
import { t } from '@/shared/i18n/t';
import { Button } from '@/shared/ui/Button';
import { ErrorIcon } from '@/shared/ui/icons';
import { menuStep } from '@/shared/ui/menuStep';
import { type CameraDevice, enumerateCameras } from '@/shared/infrastructure/camera';
import { tabStop } from '@/features/butler/viewmodels/rovingTab';

const ITEMS = '[role^="menuitem"]';
const OFF = ':off';

export function CameraList({
  message,
  current,
  focusOnOpen,
  canTurnOff,
  onPick,
  onOff,
}: {
  message: string;
  /** The label of the camera in use now. */
  current: string;
  /** Move focus into the list: the owner opened it, it did not raise itself. */
  focusOnOpen: boolean;
  /** Offer "Turn camera off" (a camera that is on but sending black). */
  canTurnOff: boolean;
  onPick: (deviceId: string) => void;
  onOff: () => void;
}) {
  const s = t().butler;
  const [devices, setDevices] = useState<readonly CameraDevice[]>([]);
  const [active, setActive] = useState<string>();
  const menu = useRef<HTMLDivElement>(null);
  const wantFocus = useRef(focusOnOpen);
  useEffect(() => {
    const focusFirst = () =>
      menu.current?.querySelector<HTMLElement>(`${ITEMS}[tabindex="0"]`)?.focus();
    void enumerateCameras().then((list) => {
      setDevices(list.filter((d) => d.deviceId !== ''));
      // The devices arrive after the first paint: land on the one in use. Sooner,
      // the focus stayed on "Turn camera off", the only item there was.
      if (wantFocus.current) requestAnimationFrame(focusFirst);
    });
  }, []);

  const arrows = (event: KeyboardEvent) => {
    const items = [...(menu.current?.querySelectorAll<HTMLElement>(ITEMS) ?? [])];
    const next = menuStep(event.key, items.indexOf(document.activeElement as HTMLElement), items.length);
    if (next === undefined) return;
    event.preventDefault();
    items[next]?.focus();
  };
  const ids = [...devices.map((d) => d.deviceId), ...(canTurnOff ? [OFF] : [])];
  const stop = tabStop(ids, active, devices.find((d) => d.label === current)?.deviceId);
  const roving = (id: string) => ({ tabIndex: stop === id ? 0 : -1, onFocus: () => setActive(id) });
  const row = 'w-full justify-start px-2.5 text-left text-[13px] font-normal';
  return (
    <div className="pop-spring pop-sheet absolute bottom-[calc(100%+15px)] left-1/2 z-10 -ml-37.5 w-75 origin-bottom rounded-2xl p-1.5">
      <p className="flex items-start gap-2 px-2.5 pt-1.5 pb-2 text-[13px] text-text-primary">
        <ErrorIcon className="mt-0.75 size-3.5 shrink-0 text-danger" />
        {message}
      </p>
      <div ref={menu} role="menu" aria-label={s.cameraList} onKeyDown={arrows}>
        {devices.map((d) => (
          <Button
            key={d.deviceId}
            role="menuitemradio"
            aria-checked={d.label === current}
            {...roving(d.deviceId)}
            variant="ghost"
            onClick={() => onPick(d.deviceId)}
            className={`${row} ${d.label === current ? 'text-text-tertiary' : ''}`}
          >
            <span className="truncate">{d.label}</span>
          </Button>
        ))}
        {canTurnOff && (
          <Button
            role="menuitem"
            {...roving(OFF)}
            variant="ghost"
            onClick={onOff}
            className={`${row} mt-1.5`}
          >
            {s.cameraOff}
          </Button>
        )}
      </div>
    </div>
  );
}
