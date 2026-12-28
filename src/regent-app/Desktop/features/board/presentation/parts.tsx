'use client';
// The small parts both pages are made of: a line with something at its end, a
// box to say one thing in, a named part of a card.
import { type FormEvent, type ReactNode, useState } from 'react';
import { t } from '@/shared/i18n/t';
import { Button } from '@/shared/ui/Button';
import { BinIcon } from '@/shared/ui/iconsPages';
import { NamedPicture, MAIN } from '@/shared/ui/shades/NamedPicture';
import { CONTROL, Labeled } from '@/features/settings/presentation/primitives';
import { REGENT } from '../domain/cards';

export const CARD = 'rounded-xl bg-surface-raised shadow-[inset_0_0_0_1px_var(--stroke-secondary)]';
export const SMALL = 'text-[13px] text-text-secondary';

export function Part({ title, children }: { title: string; children: ReactNode }) {
  return (
    <section className="mt-6">
      <h3 className="mb-2 text-[13px] font-[580] text-text-primary">{title}</h3>
      <div className="space-y-1.5">{children}</div>
    </section>
  );
}

/** One line: words (`whole`: as many lines as they need), and what to do at its end. */
export function Line({ title, about, whole = false, children }: { title: string; about?: string; whole?: boolean; children?: ReactNode }) {
  return (
    <div className="flex min-h-9 items-center gap-3">
      <div className="min-w-0 flex-1">
        <span className={`block text-text-primary ${whole ? 'text-pretty wrap-anywhere' : 'truncate'}`}>{title}</span>
        {about !== undefined && <span className={`block truncate ${SMALL}`}>{about}</span>}
      </div>
      {children}
    </div>
  );
}

export function Bin({ label, onClick }: { label: string; onClick: () => void }) {
  return (
    <button
      type="button"
      title={label}
      aria-label={label}
      className="grid size-8 shrink-0 cursor-pointer place-items-center rounded-md text-text-tertiary transition-[scale] duration-150 hover:bg-hover hover:text-text-primary active:scale-[0.94]"
      onClick={onClick}
    >
      <BinIcon className="size-4" />
    </button>
  );
}

/** A box for one thing to say. It empties when the words have arrived. */
export function Say({ label, button, placeholder, hint, autoFocus, onSay, onCancel }: {
  label: string;
  button: string;
  placeholder: string;
  hint?: string;
  autoFocus?: boolean;
  onSay: (words: string) => Promise<boolean>;
  onCancel?: () => void;
}) {
  const [words, setWords] = useState('');
  const [busy, setBusy] = useState(false);
  const say = async (e: FormEvent) => {
    e.preventDefault();
    if (words.trim() === '' || busy) return;
    setBusy(true);
    if (await onSay(words.trim())) setWords('');
    setBusy(false);
  };
  return (
    <form onSubmit={(e) => void say(e)}>
      <Labeled label={label} hint={hint}>
        <span className="flex gap-2">
          <input autoFocus={autoFocus} className={`${CONTROL} flex-1`} value={words} placeholder={placeholder} onChange={(e) => setWords(e.target.value)} />
          <Button type="submit" disabled={words.trim() === '' || busy}>
            {button}
          </Button>
          {onCancel !== undefined && (
            <Button variant="ghost" onClick={onCancel}>
              {t().profiles.cancel}
            </Button>
          )}
        </span>
      </Labeled>
    </form>
  );
}

/** Who does a card: an agent's picture, or Regent's glasses. */
export function WorkerPicture({ name, px }: { name: string; px: number }) {
  return name === REGENT ? <NamedPicture owner="profile" name={MAIN} px={px} /> : <NamedPicture owner="agent" name={name} px={px} alive />;
}

export function Problem({ text }: { text: string | undefined }) {
  if (text === undefined) return null;
  return (
    <p role="alert" className="mt-2 text-[13px] text-danger">
      {text}
    </p>
  );
}
