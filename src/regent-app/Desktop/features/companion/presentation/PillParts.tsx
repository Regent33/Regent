'use client';
// The pieces of the Regent anywhere pill: a dark capsule that always ends in
// a white stop button, and the bubbles and card below it. See-through but not
// frosted: a webview can't blur another app's pixels, so the glass is a dark
// gradient lit along its top edge.
import { useEffect, useRef, useState } from 'react';
import { invoke } from '@tauri-apps/api/core';
import { t } from '@/shared/i18n/t';

const LIT =
  'text-white shadow-[inset_0_1px_0_rgb(255_255_255/0.16),inset_0_0_0_1px_rgb(255_255_255/0.07),0_10px_30px_-6px_rgb(0_0_0/0.5)]';

/** The pill and the bubbles under it. */
export const GLASS = `bg-[linear-gradient(180deg,rgb(58_58_62/0.86),rgb(28_28_31/0.9))] ${LIT}`;

/** The drawing's card: the same glass made solid, so the page behind never
 * shows through a figure's lines. Its fill is CompanionCard's `--bg`. */
export const GLASS_SOLID = `bg-[rgb(30_30_33)] ${LIT}`;

/** Ends the session. Esc works from any app; this is for the pointer. */
export function StopButton({ title, onClick }: { title: string; onClick: () => void }) {
  return (
    <button
      type="button"
      title={title}
      aria-label={title}
      onClick={onClick}
      onPointerDown={(e) => e.stopPropagation()}
      className="grid size-7 shrink-0 cursor-default place-items-center rounded-full bg-white transition-transform hover:bg-[#ECECEC] active:scale-95"
    >
      <span className="size-[9px] rounded-[2px] bg-[#111]" />
    </button>
  );
}

/** The mic is open: four bars that move with it. Speech RMS sits around
 * 0.02-0.2, so it is scaled up to be seen. */
const SHAPE = [0.55, 1, 0.75, 0.45];
export function Bars({ level }: { level: number }) {
  const amp = Math.min(1, Math.sqrt(level) * 2.4);
  return (
    <span aria-hidden className="flex h-4 shrink-0 items-center gap-[3px]">
      {SHAPE.map((k, i) => (
        <span
          key={i}
          className="w-[3px] rounded-full bg-white transition-[height] duration-75"
          style={{ height: `${4 + Math.round(amp * k * 11)}px` }}
        />
      ))}
    </span>
  );
}

/** Ctrl + Alt + Space: type in the pill itself. Enter sends; Esc (from the
 * shell's hook) or the stop button drops it. */
export function TypeBox({ hint, onSubmit }: { hint: string; onSubmit: (text: string) => void }) {
  const [text, setText] = useState('');
  const input = useRef<HTMLInputElement>(null);
  useEffect(() => {
    let mounted = true;
    const focus = () => { if (mounted) input.current?.focus({ preventScroll: true }); };
    window.addEventListener('focus', focus);
    const lent = invoke('companion_typing').then(focus, focus);
    return () => {
      mounted = false;
      window.removeEventListener('focus', focus);
      // Only once it has been lent: overtaken, the overlay would keep it.
      void lent.then(() => invoke('companion_typed')).catch(() => undefined);
    };
  }, []);
  return (
    <>
      <input
        // The overlay has just been lent the keyboard for exactly this.
        ref={input}
        autoFocus
        value={text}
        onChange={(e) => setText(e.target.value)}
        onKeyDown={(e) => {
          if (e.key === 'Enter' && !e.nativeEvent.isComposing && text.trim()) onSubmit(text);
        }}
        // Typing, not dragging the pill.
        onPointerDown={(e) => e.stopPropagation()}
        placeholder={hint}
        aria-label={hint}
        className="min-w-0 flex-1 cursor-text select-text bg-transparent text-[13px] font-semibold text-white caret-white outline-none placeholder:font-medium placeholder:text-white/50"
      />
      <button type="button" aria-label={t().butler.companion.send} disabled={!text.trim()}
        onPointerDown={(event) => event.stopPropagation()} onClick={() => onSubmit(text)}
        className="shrink-0 rounded-md border border-white/20 px-1.5 py-0.5 text-xs text-white disabled:opacity-50">
        ↵
      </button>
    </>
  );
}

/** Two answers to a question below the pill, the first one primary. Clicks
 * only: the keys that opened the pill never answer it. */
export function Choice({ yes, no, onAnswer }: { yes: string; no: string; onAnswer: (yes: boolean) => void }) {
  const base = 'h-7 cursor-default rounded-full px-3.5 text-[12px] font-semibold transition-colors active:scale-95';
  return (
    <div className="mt-2.5 flex gap-2" onPointerDown={(e) => e.stopPropagation()}>
      <button type="button" onClick={() => onAnswer(true)} className={`${base} bg-white text-[#111] hover:bg-[#ECECEC]`}>
        {yes}
      </button>
      <button
        type="button"
        onClick={() => onAnswer(false)}
        className={`${base} bg-white/10 text-white/85 shadow-[inset_0_0_0_1px_rgb(255_255_255/0.14)] hover:bg-white/15`}
      >
        {no}
      </button>
    </div>
  );
}
