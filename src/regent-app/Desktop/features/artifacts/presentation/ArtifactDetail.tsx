'use client';
// The picked file: a bar that says how it is shown and opens it elsewhere, and
// under it the view for its kind (domain/views.ts). Each view is loaded when a
// file first needs it.
import { type ReactNode, Suspense, lazy, useState } from 'react';
import { t } from '@/shared/i18n/t';
import { openMade, revealInFolder } from '@/shared/infrastructure/opener';
import { Button } from '@/shared/ui/Button';
import { ErrorState } from '@/shared/ui/ErrorState';
import { FolderIcon } from '@/shared/ui/icons';
import { ExternalIcon } from '@/shared/ui/iconsMedia';
import { ZoomableImage } from '@/shared/ui/markdown/ZoomableImage';
import { Segmented } from '@/shared/ui/Segmented';
import type { ArtifactFileRow } from '@/features/artifacts/viewmodels/useArtifactsList';
import { type ArtifactDetail as Detail, useArtifactDetail } from '@/features/artifacts/viewmodels/useArtifactDetail';
import { fileUrl, readStart } from '../data/artifactFile';
import { RAW_LIMIT, type View, ending, isText, sizeText, viewOf } from '../domain/views';
import { useRead } from '../viewmodels/useRead';
import { CantShow, CopyButton, Waiting } from './preview/CantShow';
import { MediaView } from './preview/MediaView';
import { RawText, TextPreview } from './preview/TextView';

const DOCUMENTS = {
  pdf: lazy(() => import('./preview/PdfView').then((m) => ({ default: m.PdfView }))),
  word: lazy(() => import('./preview/WordView').then((m) => ({ default: m.WordView }))),
  sheet: lazy(() => import('./preview/SheetView').then((m) => ({ default: m.SheetView }))),
  slides: lazy(() => import('./preview/SlidesView').then((m) => ({ default: m.SlidesView }))),
};
type Mode = 'preview' | 'raw';

/** The bar's right end leaves room for the pop-up's own close button. It goes
 * when there is nothing to show: that card has the same buttons. */
function Bar({ path, stays = false, children }: { path: string; stays?: boolean; children?: ReactNode }) {
  const s = t().artifacts;
  return (
    <div
      className={`flex h-13 shrink-0 items-center gap-1 border-b border-stroke-tertiary pr-14 pl-4 ${stays ? '' : 'has-[~[data-cant-show]]:hidden'}`}
    >
      <div className="mr-auto flex min-w-0 items-center gap-3 text-xs text-text-secondary">{children}</div>
      <Button variant="ghost" size="sm" onClick={() => void openMade(path)}>
        <ExternalIcon className="size-3.75" />
        {s.openFile}
      </Button>
      <Button variant="ghost" size="iconSm" aria-label={s.showInFolder} title={s.showInFolder} onClick={() => revealInFolder(path)}>
        <FolderIcon className="size-3.75" />
      </Button>
    </div>
  );
}

/** A file made of words. The engine sends short ones along. Of a long one the
 * first part is read here and shown raw, or as a table, which draws row by row. */
function TextFile({
  file,
  view,
  detail,
  mode,
  onMode,
}: {
  file: ArtifactFileRow;
  view: View;
  detail: Detail;
  mode: Mode;
  onMode: (mode: Mode) => void;
}) {
  const s = t().artifacts;
  const short = detail.text !== undefined || view === 'picture';
  const read = useRead(file.rel, async () => {
    if (detail.text !== undefined) return { text: detail.text, cut: false };
    const { bytes, total } = await readStart(file.rel, RAW_LIMIT);
    return { text: new TextDecoder().decode(bytes), cut: total > bytes.length };
  });
  const both = short || view === 'table';
  const raw = mode === 'raw' || !both;
  const cut = read.state === 'ready' && read.value.cut;
  return (
    <>
      <Bar path={detail.abs} stays>
        {both && (
          <Segmented
            className="shrink-0"
            label={s.viewLabel}
            value={mode}
            onChange={onMode}
            options={[
              { id: 'preview', label: s.preview },
              { id: 'raw', label: s.raw },
            ]}
          />
        )}
        {raw && read.state === 'ready' && <CopyButton text={read.value.text} label={s.copyText} />}
        {(cut || !both) && (
          <span role="status" className="line-clamp-2">
            {cut ? s.textCut(sizeText(RAW_LIMIT)) : s.tooLarge}
          </span>
        )}
        {!raw && view === 'page' && <span className="line-clamp-2">{s.pageNote}</span>}
      </Bar>
      {!raw && view === 'picture' ? (
        <Picture file={file} detail={detail} />
      ) : read.state === 'loading' ? (
        <Waiting />
      ) : read.state === 'failed' ? (
        <CantShow cause={read.cause} path={detail.abs} />
      ) : raw ? (
        <RawText text={read.value.text} />
      ) : (
        <TextPreview view={view} rel={file.rel} text={read.value.text} name={file.name} path={detail.abs} />
      )}
    </>
  );
}

function Picture({ file, detail }: { file: ArtifactFileRow; detail: Detail }) {
  const [failed, setFailed] = useState<string>();
  if (failed === file.rel) return <CantShow why={t().artifacts.noPreview} path={detail.abs} />;
  return (
    // A drawing often says no size of its own and would shrink to nothing.
    <div
      className={`grid min-h-0 flex-1 place-items-center overflow-auto p-6 ${ending(file.name) === 'svg' ? '[&_img]:w-[min(36rem,50vw)]' : ''}`}
    >
      <ZoomableImage
        src={detail.dataBase64 === undefined ? fileUrl(file.rel) : `data:${detail.mime};base64,${detail.dataBase64}`}
        alt={file.name}
        onError={() => setFailed(file.rel)}
      />
    </div>
  );
}

function Shown({ file, view, detail }: { file: ArtifactFileRow; view: View; detail: Detail }) {
  const s = t().artifacts;
  const path = detail.abs;
  if (view === 'none') return <CantShow why={s.noPreview} path={path} />;
  if (view === 'picture')
    return (
      <>
        <Bar path={path} />
        <Picture file={file} detail={detail} />
      </>
    );
  if (view === 'video' || view === 'sound')
    return (
      <>
        <Bar path={path} />
        <MediaView key={file.rel} rel={file.rel} name={file.name} path={path} sound={view === 'sound'} />
      </>
    );
  const Document = DOCUMENTS[view as keyof typeof DOCUMENTS];
  return (
    <>
      <Bar path={path}>{view !== 'pdf' && <span className="line-clamp-2">{s.simplified}</span>}</Bar>
      <Suspense fallback={<Waiting />}>
        <Document key={file.rel} rel={file.rel} path={path} />
      </Suspense>
    </>
  );
}

export function ArtifactDetail({ file }: { file?: ArtifactFileRow }) {
  const { detail, loading, error } = useArtifactDetail(file?.rel);
  // Stays as you go through the files.
  const [mode, setMode] = useState<Mode>('preview');
  if (error !== undefined) return <ErrorState description={error} />;
  if (file === undefined || detail === undefined || loading || detail.path !== file.rel) return file === undefined ? null : <Waiting />;
  const view = viewOf(file.name, detail.kind);
  return isText(view, file.name) ? (
    <TextFile key={file.rel} file={file} view={view} detail={detail} mode={mode} onMode={setMode} />
  ) : (
    <Shown file={file} view={view} detail={detail} />
  );
}
