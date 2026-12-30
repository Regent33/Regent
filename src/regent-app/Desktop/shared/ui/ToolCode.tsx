'use client';
// The code of one step, in a small window. While Regent writes it scrolls along
// and ends where he is; a click opens all of it (owner's choice, 2026-12-30).
import { useEffect, useMemo, useRef, useState } from 'react';
import { t } from '@/shared/i18n/t';
import type { ToolCodeDetail } from '@/shared/kernel/transcript';
import { type CodeLine, CodeLines, languageOf, patchedFiles, patchLines } from '@/shared/ui/CodeLines';
import { diffLines } from '@/shared/ui/diffLines';

/** So many lines stand in the window; fewer need none. */
const SHOWN = 7;
const ALONG_MS = 1100;

/** The files a step writes. */
export const filesOf = (code: ToolCodeDetail): readonly string[] =>
  code.path === undefined ? patchedFiles(code.patch ?? '') : [code.path];

export function linesOf({ kind, before, after, patch }: ToolCodeDetail): readonly CodeLine[] {
  if (patch !== undefined) {
    const lines = patchLines(patch);
    // The row above says the name already, unless there are several.
    return lines.filter((line) => line.kind === 'hunk').length > 1 ? lines : lines.filter((line) => line.kind !== 'hunk');
  }
  if (kind === 'replace' && before !== undefined && after !== undefined) return diffLines(before, after);
  return (after ?? before ?? '').replace(/\n$/, '').split('\n').map((text) => ({ kind: 'added', text }));
}

/** `along`: written just now. */
export function CodeWindow({ code, along = false }: { code: ToolCodeDetail; along?: boolean }) {
  const lines = useMemo(() => linesOf(code), [code]);
  const [whole, setWhole] = useState(false);
  const view = useRef<HTMLDivElement>(null);
  const more = lines.length > SHOWN;
  useEffect(() => {
    const box = view.current;
    if (box === null || !more || whole || !along) return undefined;
    const end = box.scrollHeight - box.clientHeight;
    if (matchMedia('(prefers-reduced-motion: reduce)').matches) {
      box.scrollTop = end;
      return undefined;
    }
    const began = performance.now();
    let frame = requestAnimationFrame(function step(now) {
      const part = Math.min(1, (now - began) / ALONG_MS);
      box.scrollTop = end * (1 - (1 - part) ** 3);
      if (part < 1) frame = requestAnimationFrame(step);
    });
    return () => cancelAnimationFrame(frame);
  }, [along, more, whole, lines]);
  const s = t().chat.transcript;
  return (
    <div className="relative mx-2 mt-0.5 mb-2 overflow-hidden rounded-lg bg-well">
      <div
        ref={view}
        className={`py-2 ${whole ? 'max-h-96 overflow-auto' : more ? `h-[156px] overflow-hidden ${along ? 'mask-t-from-75%' : 'mask-b-from-60%'}` : 'overflow-x-auto'}`}
      >
        <CodeLines lines={lines} language={languageOf(filesOf(code)[0])} />
      </div>
      {more && (
        <button
          type="button"
          aria-expanded={whole}
          onClick={() => setWhole(!whole)}
          className="absolute right-2.5 bottom-2 cursor-pointer rounded-md bg-(--sheet) px-2 py-0.75 text-[11.5px] text-text-secondary ring-1 ring-stroke-tertiary hover:text-text-primary"
        >
          {whole ? s.showLess : s.showLines(lines.length)}
        </button>
      )}
    </div>
  );
}
