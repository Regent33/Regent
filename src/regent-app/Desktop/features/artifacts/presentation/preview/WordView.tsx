'use client';
// A Word file on its paper. A page ends only where its author ended it, so one
// can be longer than a printed one.
import { useMemo, useState } from 'react';
import { t } from '@/shared/i18n/t';
import { Button } from '@/shared/ui/Button';
import { readOffice } from '../../data/officeFile';
import { type Block, readWord } from '../../domain/office/word';
import { useRead } from '../../viewmodels/useRead';
import { useZoom } from '../../viewmodels/useZoom';
import { CantShow, Waiting } from './CantShow';
import { LEAF } from './Pages';
import { Blocks } from './WordBlocks';
import { ZoomBar } from './ZoomBar';

/** So many paragraphs at once; a book is drawn on request. */
const STEP = 600;

/** The first `count` blocks, still sheet by sheet. */
function upTo(sheets: readonly (readonly Block[])[], count: number): (readonly Block[])[] {
  let left = count;
  return sheets.flatMap((sheet, i) => {
    if (left <= 0 && i > 0) return [];
    const part = sheet.length > left ? sheet.slice(0, left) : sheet;
    left -= sheet.length;
    return [part];
  });
}

export function WordView({ rel, path }: { rel: string; path: string }) {
  const s = t().artifacts;
  const [count, setCount] = useState(STEP);
  const read = useRead(
    rel,
    () => readOffice(rel, readWord),
    (file) => file.close(),
  );
  const word = read.state === 'ready' ? read.value.value : undefined;
  const zoom = useZoom(word?.width ?? 816);
  const sheets = useMemo(() => upTo(word?.sheets ?? [], count), [word, count]);
  if (read.state === 'failed') return <CantShow cause={read.cause} path={path} />;
  return (
    <div className="relative flex min-h-0 flex-1 flex-col">
      <div
        ref={zoom.box}
        tabIndex={0}
        role="region"
        aria-label={s.pages}
        onKeyDown={zoom.onKeyDown}
        className="min-h-0 flex-1 overflow-auto bg-well -outline-offset-2 [scrollbar-gutter:stable]"
      >
        {word === undefined ? (
          <div className="flex h-full">
            <Waiting />
          </div>
        ) : (
          <div className="w-max min-w-full px-6 pt-6 pb-14 select-text">
            {zoom.width > 0 &&
              sheets.map((blocks, i) => (
                <div
                  key={i}
                  className={`mx-auto mb-4 ${LEAF}`}
                  style={{
                    width: word.width,
                    minHeight: sheets.length > 1 ? word.height / 2 : word.height,
                    padding: word.pad.map((side) => `${side}px`).join(' '),
                    background: word.back,
                    zoom: zoom.scale,
                  }}
                >
                  <Blocks blocks={blocks} />
                </div>
              ))}
            {word.sheets.reduce((n, sheet) => n + sheet.length, 0) > count && (
              <Button variant="secondary" className="mx-auto flex! bg-paper" onClick={() => setCount(count + STEP)}>
                {s.more}
              </Button>
            )}
          </div>
        )}
      </div>
      {word !== undefined && <ZoomBar zoom={zoom} />}
    </div>
  );
}
