'use client';
// A fenced code block: language label, run (commands, in a chat) and copy in the
// header, Shiki-highlighted
// body (falls back to a plain <pre> while the highlighter loads or for an
// unsupported language), collapsing behind ExpandableBlock past ~400px.
import { Fragment, useContext, useEffect, useState } from 'react';
import { t } from '@/shared/i18n/t';
import { copyText } from '@/shared/infrastructure/clipboard';
import { CheckIcon, CopyIcon } from '@/shared/ui/icons';
import { RunIcon } from '@/shared/ui/iconsPages';
import { ExpandableBlock } from '@/shared/ui/markdown/ExpandableBlock';
import { highlightCode } from '@/shared/ui/markdown/highlighter';
import { RunCode, commandsOf } from '@/shared/ui/markdown/runCode';
import { PathText } from '@/shared/ui/PathText';
import { useInnerHtml } from '@/shared/ui/useInnerHtml';

/** Blocks with nothing to highlight render as text, so the file paths in
 * them (a list of what Regent made, say) can be Ctrl+click links. */
const PLAIN = new Set(['', 'text', 'txt', 'plain', 'plaintext', 'output', 'console', 'log']);

function CopyButton({ text }: { text: string }) {
  const s = t().chat.markdown;
  const [copied, setCopied] = useState(false);

  useEffect(() => {
    if (!copied) return;
    const id = setTimeout(() => setCopied(false), 1600);
    return () => clearTimeout(id);
  }, [copied]);

  return (
    <button
      type="button"
      aria-label={copied ? s.copied : s.copyCode}
      onClick={() => {
        void copyText(text).then((ok) => setCopied(ok));
      }}
      className="shrink-0 rounded-sm p-1 text-text-tertiary transition-colors hover:bg-stroke-secondary hover:text-text-primary"
    >
      {copied ? <CheckIcon className="size-3.5" /> : <CopyIcon className="size-3.5" />}
    </button>
  );
}

/** `whole`: a file of its own, never folded away. */
export function CodeBlock({ language, code, whole = false }: { language: string; code: string; whole?: boolean }) {
  const Fold = whole ? Fragment : ExpandableBlock;
  const trimmed = code.replace(/\n+$/, '');
  const label = language.trim().toLowerCase();
  const [html, setHtml] = useState<string | undefined>(undefined);

  useEffect(() => {
    let alive = true;
    setHtml(undefined);
    if (PLAIN.has(label)) return;
    void highlightCode(trimmed, label).then((result) => {
      if (alive) setHtml(result);
    });
    return () => {
      alive = false;
    };
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [trimmed, label]);
  const highlighted = useInnerHtml(html ?? '');
  const run = useContext(RunCode);
  const commands = run === undefined ? undefined : commandsOf(label, trimmed);
  // How often it was run: each time a fresh terminal.
  const [runs, setRuns] = useState(0);
  const [open, setOpen] = useState(false);
  const s = t().chat.markdown;

  return (
    <div className="my-2 overflow-hidden rounded-md bg-hover">
      <div className="flex items-center justify-between gap-2 px-3 py-1.5">
        <span className="font-mono text-xs text-text-tertiary">
          {label !== '' ? label : 'text'}
        </span>
        <span className="flex items-center gap-1">
          {commands !== undefined && (
            <button
              type="button"
              disabled={run?.ready !== true}
              onClick={() => {
                setRuns((n) => n + 1);
                setOpen(true);
              }}
              className="flex h-7 shrink-0 cursor-pointer items-center gap-1 rounded-sm px-1.5 text-xs text-text-secondary transition-colors hover:bg-stroke-secondary hover:text-text-primary disabled:cursor-default disabled:opacity-50"
            >
              <RunIcon className="size-3.5" />
              {open ? s.runAgain : s.run}
            </button>
          )}
          <CopyButton text={trimmed} />
        </span>
      </div>
      <Fold>
        {html !== undefined ? (
          <div
            className="[&>pre]:!m-0 [&>pre]:!bg-transparent [&>pre]:overflow-x-auto [&>pre]:px-3 [&>pre]:pb-3 [&>pre]:font-mono [&>pre]:text-xs [&>pre]:leading-relaxed"
            dangerouslySetInnerHTML={highlighted}
          />
        ) : (
          <pre className="m-0 overflow-x-auto px-3 pb-3 font-mono text-xs leading-relaxed text-text-primary">
            {PLAIN.has(label) ? <PathText text={trimmed} /> : trimmed}
          </pre>
        )}
      </Fold>
      {open && run !== undefined && commands !== undefined && <run.Runner key={runs} code={commands} onClose={() => setOpen(false)} />}
    </div>
  );
}
