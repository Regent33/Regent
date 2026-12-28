'use client';
// A PDF in the window's own reader: pages, zoom, search, marking and printing
// come with it. It gets the bytes and no address, so a document can't ask the
// App or the internet for more.
import { t } from '@/shared/i18n/t';
import { TooBig } from '../../data/officeFile';
import { readStart } from '../../data/artifactFile';
import { useRead } from '../../viewmodels/useRead';
import { CantShow, Waiting } from './CantShow';

const MOST = 200 * 1024 * 1024;

/** The file as an address of this window's own, or why it can't be shown. */
async function pdfUrl(rel: string): Promise<string> {
  const { bytes, total } = await readStart(rel, MOST);
  if (total > MOST) throw new TooBig();
  // Readers allow for a little before the mark, so look for it near the start.
  if (!new TextDecoder('latin1').decode(bytes.subarray(0, 1024)).includes('%PDF-')) throw new Error('not a PDF');
  return URL.createObjectURL(new Blob([bytes], { type: 'application/pdf' }));
}

export function PdfView({ rel, path }: { rel: string; path: string }) {
  const read = useRead(rel, () => pdfUrl(rel), URL.revokeObjectURL);
  // A window without a reader of its own would offer a download instead.
  if (navigator.pdfViewerEnabled === false) return <CantShow why={t().artifacts.noReader} path={path} />;
  if (read.state === 'loading') return <Waiting />;
  if (read.state === 'failed') return <CantShow cause={read.cause} path={path} />;
  const name = rel.split(/[\\/]/).at(-1);
  return <iframe title={name} src={`${read.value}#view=FitH&navpanes=0`} className="min-h-0 w-full flex-1 bg-leaf" />;
}
