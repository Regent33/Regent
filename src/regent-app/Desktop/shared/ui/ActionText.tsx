'use client';
// What a permission question is about. A long one is folded: its first lines, how
// many there are, and the answer buttons stay in sight below (owner, 2026-12-29).
import { useId, useState } from 'react';
import { t } from '@/shared/i18n/t';
import { ChevronDownIcon } from '@/shared/ui/icons';
import { actionLines } from '../../../../shared/contracts/actionLines';

/** More than this gets folded. About six lines of the card. */
const [LINES, SIGNS] = [6, 420];

export function ActionText({ lead, action }: { lead?: string; action: string }) {
  const s = t().chat.transcript;
  const id = useId();
  const [open, setOpen] = useState(false);
  const lines = actionLines(action);
  const text = lines.join('\n');
  if (lines.length <= LINES && text.length <= SIGNS) {
    return (
      <p className="mt-0.5 text-[13px] whitespace-pre-wrap wrap-anywhere text-text-secondary">
        {lead !== undefined && `${lead} · `}{text}
      </p>
    );
  }
  return (
    <div className="mt-0.5">
      {lead !== undefined && <p className="text-[13px] text-text-secondary">{lead}</p>}
      <pre
        id={id}
        tabIndex={open ? 0 : undefined}
        className={`mt-1.5 rounded-md bg-well px-3 py-2 font-mono text-xs leading-[1.6] whitespace-pre-wrap wrap-anywhere text-text-secondary ${
          open ? 'max-h-[50vh] overflow-y-auto' : 'max-h-32 overflow-hidden mask-b-from-60%'
        }`}
      >
        {text}
      </pre>
      <button
        type="button"
        aria-expanded={open}
        aria-controls={id}
        className="mt-1.5 mb-1.5 flex cursor-pointer items-center gap-1 rounded text-xs font-medium text-text-secondary hover:text-text-primary"
        onClick={() => setOpen(!open)}
      >
        <ChevronDownIcon className={`size-3.5 transition-transform duration-150 ${open ? 'rotate-180' : ''}`} />
        {open ? s.showLess : s.showLines(lines.length)}
      </button>
    </div>
  );
}
