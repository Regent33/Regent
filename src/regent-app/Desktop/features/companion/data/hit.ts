// The overlay ignores the mouse; the shell lets it take clicks only while the
// cursor is over this rect (the pill's close button), so the rest of the
// overlay stays click-through. `null`: no button up.
import { invoke } from '@tauri-apps/api/core';

type Rect = { x: number; y: number; width: number; height: number };

let sent = 'null';

export function reportHit(rect: Rect | null): void {
  const key = JSON.stringify(rect);
  if (key === sent) return;
  sent = key;
  void invoke('companion_hit', { rect }).catch(() => undefined);
}
