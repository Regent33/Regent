'use client';
// The quiet row of buttons under a message: copy, edit, try again. Under older
// messages it comes with the pointer or the keyboard; its room is always kept,
// so nothing moves. `data-turn-row`: the message under it comes that much closer.
import { type ReactNode, useEffect, useState } from 'react';
import { t } from '@/shared/i18n/t';
import { copyText } from '@/shared/infrastructure/clipboard';
import { CheckIcon, CopyIcon } from '@/shared/ui/icons';

export function TurnRow({ quiet, end = false, children }: { quiet: boolean; end?: boolean; children: ReactNode }) {
  return (
    <div
      data-turn-row=""
      className={`flex gap-0.5 pt-1 text-text-tertiary ${end ? '-mr-1.5 justify-end' : '-ml-1.5'} ${
        quiet ? 'opacity-0 transition-opacity duration-150 focus-within:opacity-100 group-hover/turn:opacity-100' : ''
      }`}
    >
      {children}
    </div>
  );
}

export function TurnButton({ label, onClick, focus = false, said = false, children }: {
  label: string;
  onClick: () => void;
  focus?: boolean;
  /** Show the label beside the sign. */
  said?: boolean;
  children?: ReactNode;
}) {
  return (
    <button
      type="button"
      aria-label={label}
      title={label}
      autoFocus={focus}
      onClick={onClick}
      className={`inline-flex h-7 items-center justify-center gap-1.5 rounded-md text-xs font-[550] ${said ? 'px-2 text-text-secondary' : 'w-7'} transition-[color,background-color,scale] duration-150 hover:bg-hover hover:text-text-primary active:scale-[0.94] [&>svg]:size-4`}
    >
      {children}
      {said && label}
    </button>
  );
}

export function CopyTurn({ text }: { text: string }) {
  const s = t().chat;
  const [copied, setCopied] = useState(false);
  useEffect(() => {
    if (!copied) return;
    const id = setTimeout(() => setCopied(false), 1600);
    return () => clearTimeout(id);
  }, [copied]);
  return (
    <TurnButton label={copied ? s.markdown.copied : s.turn.copy} onClick={() => void copyText(text).then(setCopied)}>
      {copied ? <CheckIcon /> : <CopyIcon />}
    </TurnButton>
  );
}
