'use client';
// The prompt box, the same one on the start page (one long bar) and under a
// project's conversation (the words over the buttons, as the pane is narrow):
// the message box of a chat, Enter to send and Shift+Enter for a new line.
// `locked` turns it off with a reason that is its tooltip, and `describedBy`
// points at the line that says why.
import { useRef, useState } from 'react';
import { afterEffortSave } from '@/shared/ui/effort/settings';
import { EffortPill } from '@/shared/ui/effort/EffortPill';
import { t } from '@/shared/i18n/t';
import { Button } from '@/shared/ui/Button';
import { CloseIcon, PaperclipIcon, SendIcon, StopIcon } from '@/shared/ui/icons';
import { referenceError, REFERENCE_TYPES } from '../domain/references';

export interface PromptBoxProps {
  readonly variant: 'hero' | 'pane';
  readonly value: string;
  readonly onChange: (value: string) => void;
  readonly onSubmit: (files: readonly File[]) => void;
  readonly placeholder: string;
  readonly busy?: boolean;
  readonly onStop?: () => void;
  /** Why the box is off, or nothing when it works. */
  readonly locked?: string;
  readonly describedBy?: string;
  readonly autoFocus?: boolean;
}

export function PromptBox(p: PromptBoxProps) {
  const s = t().create;
  const pane = p.variant === 'pane';
  const off = p.locked !== undefined;
  const picker = useRef<HTMLInputElement>(null);
  const [files, setFiles] = useState<File[]>([]);
  const [problem, setProblem] = useState<string>();
  const add = (incoming: FileList) => {
    const next = [...files, ...Array.from(incoming)];
    const error = referenceError(next);
    setProblem(error);
    if (!error) setFiles(next);
  };
  const submit = () => {
    if (off || p.busy || !p.value.trim()) return;
    afterEffortSave(() => p.onSubmit(files));
    setFiles([]);
    setProblem(undefined);
  };
  return (
    <form
      onSubmit={(e) => {
        e.preventDefault();
        submit();
      }}
    >
      <input hidden ref={picker} type="file" multiple accept={REFERENCE_TYPES} onChange={(event) => {
        if (event.target.files?.length) add(event.target.files);
        event.target.value = '';
      }} />
      {(files.length > 0 || problem !== undefined) && (
        <div className="mb-1.5 flex flex-wrap items-center gap-1.5 px-1">
          {files.map((file, i) => (
            <span key={i} title={file.name} className="flex max-w-full items-center gap-1 rounded-md bg-well pl-2.5 text-xs text-text-secondary">
              <span className="truncate">{file.name}</span>
              <button type="button" aria-label={s.removeFile(file.name)}
                className="grid size-6 shrink-0 cursor-pointer place-items-center rounded-sm text-text-tertiary hover:text-text-primary"
                onClick={() => {
                  setFiles(files.filter((_, j) => i !== j));
                  setProblem(undefined);
                }}>
                <CloseIcon className="size-3" />
              </button>
            </span>
          ))}
          {problem !== undefined && <p role="alert" className="text-xs text-danger">{problem}</p>}
        </div>
      )}
      <div className={`glass-bar flex items-end gap-1 rounded-2xl ${pane ? 'flex-wrap p-2' : 'p-2.75'}`}>
        <textarea
          onPaste={(e) => {
            if (e.clipboardData.files.length && !p.busy) {
              e.preventDefault();
              add(e.clipboardData.files);
            }
          }}
          aria-label={s.promptLabel}
          aria-describedby={p.describedBy}
          title={p.locked}
          rows={1}
          autoFocus={p.autoFocus}
          disabled={off}
          className={`field-sizing-content min-w-0 resize-none bg-transparent px-2 py-2 leading-5 text-text-primary outline-none placeholder:text-text-tertiary disabled:cursor-not-allowed disabled:opacity-60 ${
            pane ? 'max-h-40 w-full text-sm' : 'order-1 max-h-52 flex-1 text-[15px]'
          }`}
          placeholder={off ? p.locked : p.placeholder}
          value={p.value}
          onChange={(e) => p.onChange(e.target.value)}
          onKeyDown={(e) => {
            if (e.key === 'Enter' && !e.shiftKey && !e.nativeEvent.isComposing) {
              e.preventDefault();
              submit();
            }
          }}
        />
        <Button variant="ghost" size="icon" className={`shrink-0 ${pane ? 'mr-auto' : ''}`} aria-label={s.addFiles} title={s.addFiles}
          disabled={off || p.busy} onClick={() => picker.current?.click()}>
          <PaperclipIcon />
        </Button>
        <div className={`flex shrink-0 items-center gap-1 ${pane ? '' : 'order-2'}`}>
          <EffortPill />
          {p.busy ? (
            <Button size="icon" aria-label={s.stop} className="foam size-9 shrink-0" onClick={p.onStop}>
              <StopIcon />
            </Button>
          ) : (
            <Button
              type="submit"
              size="icon"
              aria-label={s.send}
              className="foam size-9 shrink-0 disabled:opacity-100!"
              disabled={off || p.value.trim() === ''}
            >
              <SendIcon />
            </Button>
          )}
        </div>
      </div>
    </form>
  );
}
