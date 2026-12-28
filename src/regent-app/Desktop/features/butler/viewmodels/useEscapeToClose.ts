'use client';
import { useEffect } from 'react';

/**
 * Esc leaves Butler, except while a question card is up, where Esc is the
 * card's own "skip". Without that guard one press would skip the question AND
 * tear the call down, because the card only preventDefaults it. The App's menu
 * and Settings stay in reach on a call: with a pop-up open, Esc is for that.
 * With a picture in full screen, Esc only leaves full screen.
 */
const POPUP = '.pop-dialog, .pop-menu, .pop-spring';

export function useEscapeToClose(onClose: () => void, questionOpen: boolean): void {
  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      if (e.key !== 'Escape' || questionOpen || document.querySelector(POPUP) !== null) return;
      if (document.fullscreenElement) void document.exitFullscreen();
      else onClose();
    };
    window.addEventListener('keydown', onKey);
    return () => window.removeEventListener('keydown', onKey);
  }, [onClose, questionOpen]);
}
