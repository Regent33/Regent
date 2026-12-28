'use client';
// An Excel file: its sheets as tabs, one of them shown.
import { useState } from 'react';
import { language, t } from '@/shared/i18n/t';
import { Segmented } from '@/shared/ui/Segmented';
import { readOffice } from '../../data/officeFile';
import { type Workbook, readWorkbook } from '../../domain/office/sheet';
import { useRead } from '../../viewmodels/useRead';
import { CantShow, Waiting } from './CantShow';
import { Grid } from './Grid';

function OneSheet({ book, name, i, path }: { book: Workbook; name: string; i: number; path: string }) {
  const s = t().artifacts;
  const read = useRead(`${name} ${i}`, () => book.sheet(i));
  if (read.state === 'loading') return <Waiting />;
  if (read.state === 'failed') return <CantShow cause={read.cause} path={path} />;
  const sheet = read.value;
  return (
    <>
      {sheet.cut && (
        <p role="status" className="border-b border-stroke-tertiary px-4 py-2 text-xs text-text-secondary">
          {s.sheetCut(sheet.rows.length)}
        </p>
      )}
      <div
        tabIndex={0}
        role="region"
        aria-label={sheet.name}
        className="min-h-0 flex-1 overflow-auto bg-(--leaf) -outline-offset-2 [color-scheme:light]"
      >
        <Grid sheet={sheet} looks={book.looks} />
      </div>
    </>
  );
}

export function SheetView({ rel, path }: { rel: string; path: string }) {
  const [picked, setPicked] = useState('0');
  const read = useRead(
    rel,
    () => readOffice(rel, (file) => readWorkbook(file, language())),
    (file) => file.close(),
  );
  if (read.state === 'loading') return <Waiting />;
  if (read.state === 'failed') return <CantShow cause={read.cause} path={path} />;
  const book = read.value.value;
  return (
    <div className="flex min-h-0 flex-1 flex-col">
      <OneSheet key={picked} book={book} name={rel} i={Number(picked)} path={path} />
      {book.names.length > 1 && (
        <div className="border-t border-stroke-tertiary px-3 py-2">
          <Segmented
            label={t().artifacts.sheets}
            value={picked}
            onChange={setPicked}
            options={book.names.map((name, i) => ({ id: String(i), label: name }))}
          />
        </div>
      )}
    </div>
  );
}
