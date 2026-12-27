'use client';
// The startup screen, shown until the deacon answers, then faded into the
// shell. Regent's shades drop onto the dotted paper, which gives way where they
// land (SplashDots), and bounce; then every couple of seconds they
// slide down to let a pair of pixel eyes peek over the frame, look about and
// blink. The longer Regent takes, the quicker they peek. When it answers they
// hop up and out as the shell fades in: the splash never waits for them.
// Motion lives in app/brand.css (`peek-*`); still under reduced motion.
import { useEffect, useRef, useState } from 'react';
import { t } from '@/shared/i18n/t';
import { appearance } from '@/shared/state/appearance';
import { GlassShades } from '@/shared/ui/shades/GlassShades';
import { SplashDots } from './SplashDots';

/** One pixel of the shades here. The eyes and the slide (brand.css) are
 * measured in these: each eye is 6 x 4 of them, behind a lens. */
const PX = 5;
const LOOPS = new Set(['peek-slide', 'peek-look', 'peek-blink']);
/** Gone this long after `done`: past the shell's 300ms crossfade. */
const UNMOUNT_MS = 400;

/** Peeks quicken once Regent has kept you waiting 2s, to 1.7x by about 12s. */
const peekRate = (seconds: number) => Math.min(1.7, 1 + Math.max(0, seconds - 2) * 0.07);

function Eye({ left }: { left: number }) {
  return (
    <span
      className="peek-blink absolute bg-[#F6F2EB] shadow-[0_0_0_3px_#111]"
      style={{ left: left * PX, top: 2 * PX, width: 6 * PX, height: 4 * PX }}
    >
      <span className="peek-look absolute bg-[#111]" style={{ left: 2 * PX, top: PX, width: 2 * PX, height: 2 * PX }} />
    </span>
  );
}

export function BootSplash({ done }: { done: boolean }) {
  const stage = useRef<HTMLDivElement>(null);
  const [gone, setGone] = useState(false);
  const { dots } = appearance();
  const [calm] = useState(() => matchMedia('(prefers-reduced-motion: reduce)').matches);

  useEffect(() => {
    if (done) {
      const id = window.setTimeout(() => setGone(true), UNMOUNT_MS);
      return () => window.clearTimeout(id);
    }
    const start = performance.now();
    const id = window.setInterval(() => {
      const rate = peekRate((performance.now() - start) / 1000);
      for (const a of stage.current?.getAnimations({ subtree: true }) ?? []) {
        if (a instanceof CSSAnimation && LOOPS.has(a.animationName)) a.updatePlaybackRate(rate);
      }
    }, 250);
    return () => window.clearInterval(id);
  }, [done]);

  // Unmounted once faded, so nothing loops behind the shell.
  if (gone) return null;
  return (
    <div
      aria-hidden={done}
      className={`fixed inset-0 overflow-hidden bg-paper z-[70] flex flex-col items-center justify-center transition-opacity duration-300 ease-in ${
        done ? 'pointer-events-none opacity-0' : 'opacity-100'
      }`}
    >
      {dots !== 'off' && <SplashDots stage={stage} leaving={done} still={calm || dots === 'still'} />}
      <div ref={stage} className={`relative z-1 ${done ? 'peek-out' : ''}`}>
        <div className="peek-bounce relative">
          {/* Behind the lenses, so hidden until the shades slide down. */}
          <Eye left={3} />
          <Eye left={17} />
          <div className="peek-slide relative flex">
            <GlassShades px={PX} float={false} />
          </div>
        </div>
        <div className="peek-shadow splash-shadow mx-auto mt-1" />
      </div>
      <p className="relative z-1 mt-11 text-[13px] font-medium text-text-secondary">{t().splash.connecting}</p>
    </div>
  );
}
