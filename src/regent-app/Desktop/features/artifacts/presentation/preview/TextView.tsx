'use client';
// Files made of words. The preview is what they are for: a page, a table,
// coloured code. Raw is every sign of them, with line numbers.
import { type CSSProperties, Suspense, lazy, useMemo } from 'react';
import { CodeBlock } from '@/shared/ui/markdown/CodeBlock';
import { MarkdownFile } from '@/shared/ui/markdown/markdownFile';
import { Markdown } from '@/shared/ui/Markdown';
import { pageFrame } from '../../data/pageFrame';
import { readCsv } from '../../domain/csv';
import type { Sheet } from '../../domain/office/sheetGrid';
import { type View, ending } from '../../domain/views';
import { useRead } from '../../viewmodels/useRead';
import { CantShow, Waiting } from './CantShow';
import { Grid } from './Grid';

const CodeEditor = lazy(() => import('@/features/workspace/presentation/CodeEditor').then((m) => ({ default: m.CodeEditor })));
const nothing = () => {};

export function RawText({ text }: { text: string }) {
  return (
    <div className="min-h-0 flex-1 select-text">
      <Suspense fallback={<Waiting />}>
        <CodeEditor value={text} language="plaintext" readOnly onChange={nothing} onSelect={nothing} />
      </Suspense>
    </div>
  );
}

function WebPage({ rel, text, name, path }: { rel: string; text: string; name: string; path: string }) {
  const read = useRead(rel, () => pageFrame(rel, text));
  if (read.state === 'failed') return <CantShow cause={read.cause} path={path} />;
  if (read.state === 'loading') return <Waiting />;
  if (read.value === undefined) return <RawText text={text} />;
  return (
    <iframe
      title={name}
      srcDoc={read.value}
      sandbox=""
      referrerPolicy="no-referrer"
      className="min-h-0 w-full flex-1 border-0 bg-(--leaf) [color-scheme:light]"
    />
  );
}

/** A CSV file as the sheet it stands for: its first line is the head. */
function tableOf(text: string): Omit<Sheet, 'name' | 'cut'> {
  const { rows } = readCsv(text);
  const wide = Math.min(100, Math.max(1, ...rows.slice(0, 1000).map((row) => row.length)));
  // As wide as the longest of the first cells, within reason.
  const widths = Array.from({ length: wide }, (_, c) =>
    Math.min(320, Math.max(64, ...rows.slice(0, 200).map((row) => (row[c]?.length ?? 0) * 7.4 + 14))),
  );
  return {
    widths,
    merged: new Map(),
    frozen: { rows: 1, columns: 0 },
    lines: true,
    floating: [],
    rows: rows.map((row, index) => ({
      index,
      height: 22,
      cells: row.slice(0, wide).map((words, column) => ({
        column,
        text: words,
        look: index === 0 ? 1 : 0,
        side: index > 0 && NUMBER.test(words) ? ('right' as const) : ('left' as const),
      })),
    })),
  };
}
const NUMBER = /^\s*[-+]?[€$£¥]?\s*\d[\d.,\s]*%?\s*$/;
const LOOKS = [{}, { fontWeight: 650 }].map((css) => ({ css: css as Record<string, number>, format: '', sided: false, wraps: false }));
/** It has no look of its own, so it takes the App's, dark or light. */
const PLAIN = {
  '--leaf': 'var(--paper)',
  '--leaf-ink': 'var(--text-primary)',
  '--leaf-soft': 'var(--text-tertiary)',
  '--leaf-line': 'var(--stroke-tertiary)',
  '--leaf-head': 'var(--solid-pane)',
} as CSSProperties;

function Table({ text, name }: { text: string; name: string }) {
  const sheet = useMemo(() => tableOf(text), [text]);
  return (
    <div tabIndex={0} role="region" aria-label={name} style={PLAIN} className="min-h-0 flex-1 overflow-auto bg-(--leaf) -outline-offset-2">
      <Grid sheet={sheet} looks={LOOKS} />
    </div>
  );
}

export function TextPreview({ view, rel, text, name, path }: { view: View; rel: string; text: string; name: string; path: string }) {
  if (view === 'page') return <WebPage rel={rel} text={text} name={name} path={path} />;
  if (view === 'table') return <Table text={text} name={name} />;
  return (
    <div tabIndex={0} role="region" aria-label={name} className="min-h-0 flex-1 overflow-auto px-6 pt-5 pb-8 -outline-offset-2 select-text">
      {view === 'markdown' ? (
        <MarkdownFile value={{ folder: rel.slice(0, rel.lastIndexOf('/') + 1) }}>
          <div className="max-w-190">
            <Markdown text={text} />
          </div>
        </MarkdownFile>
      ) : view === 'words' ? (
        <pre className="m-0 max-w-[72ch] font-(family-name:--font-body) text-[14.5px] leading-[1.62] break-words whitespace-pre-wrap text-text-primary">
          {text}
        </pre>
      ) : (
        <CodeBlock language={ending(name)} code={text} whole />
      )}
    </div>
  );
}
