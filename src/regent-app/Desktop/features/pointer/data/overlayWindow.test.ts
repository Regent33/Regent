import { describe, expect, test } from 'bun:test';
import { holdWindow, releaseWindow } from './overlayWindow';

describe('the shared overlay window', () => {
  test('hides only when the last user lets go', () => {
    let hidden = 0;
    const hide = async () => void (hidden += 1);
    holdWindow('arrow');
    holdWindow('companion');
    releaseWindow('arrow', hide);
    expect(hidden).toBe(0);
    releaseWindow('companion', hide);
    expect(hidden).toBe(1);
  });
});
