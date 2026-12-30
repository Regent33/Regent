'use client';
// What stands where a view would be: a moment of waiting, or why there is none
// and how to get to the file all the same.
import { useEffect, useState } from 'react';
import { t } from '@/shared/i18n/t';
import { copyText } from '@/shared/infrastructure/clipboard';
import { openMade, revealInFolder } from '@/shared/infrastructure/opener';
import { Button } from '@/shared/ui/Button';
import { CheckIcon, CopyIcon, FileIcon, FolderIcon } from '@/shared/ui/icons';
import { ExternalIcon } from '@/shared/ui/iconsMedia';
import { Loader } from '@/shared/ui/Loader';

export function Waiting() {
  return (
    <div className="grid min-h-0 flex-1 place-items-center">
      <Loader />
    </div>
  );
}

export function CopyButton({ text, label, icon = false }: { text: string; label: string; /** Only its sign. */ icon?: boolean }) {
  const [copied, setCopied] = useState(false);
  useEffect(() => {
    if (!copied) return undefined;
    const id = setTimeout(() => setCopied(false), 1600);
    return () => clearTimeout(id);
  }, [copied]);
  const says = copied ? t().artifacts.copied : label;
  return (
    <Button
      variant="ghost"
      size={icon ? 'iconSm' : 'sm'}
      aria-label={says}
      title={says}
      onClick={() => void copyText(text).then(setCopied)}
    >
      {copied ? <CheckIcon className="size-3.75" /> : <CopyIcon className="size-3.75" />}
      {!icon && says}
    </Button>
  );
}

/** Why there is no view. `cause` is what went wrong, `why` says it outright. */
export function CantShow({ why, cause, path }: { why?: string; cause?: unknown; path: string }) {
  const s = t().artifacts;
  const kind = cause instanceof Error ? cause.name : '';
  const says = why ?? (kind === 'TooBig' ? s.tooLarge : kind === 'PasswordException' ? s.locked : s.broken);
  return (
    <div data-cant-show className="grid min-h-0 flex-1 place-items-center overflow-auto p-6">
      <div className="flex max-w-md flex-col items-center gap-3 text-center">
        <FileIcon className="size-8 text-text-tertiary" strokeWidth={1.2} />
        <p role="status" className="text-sm text-text-secondary">
          {says}
        </p>
        <div className="mt-1 flex flex-wrap justify-center gap-2">
          <Button size="sm" onClick={() => void openMade(path)}>
            <ExternalIcon className="size-3.75" />
            {s.openFile}
          </Button>
          <Button variant="secondary" size="sm" onClick={() => revealInFolder(path)}>
            <FolderIcon className="size-3.75" />
            {s.showInFolder}
          </Button>
          <CopyButton text={path} label={s.copyPath} />
        </div>
      </div>
    </div>
  );
}
