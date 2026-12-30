'use client';
// The row a new file or folder is named in. It stands under the toolbar rather
// than inside the tree, so it says where the new one goes: on its own it looked
// like the top folder, however deep the chosen one was.
import { useState } from 'react';
import { t } from '@/shared/i18n/t';

export function NewEntry({ kind, parent, onCreate, onClose }: {
  kind: 'file' | 'dir';
  /** Within the open folder; empty for its top. */
  parent: string;
  onCreate: (path: string) => void;
  onClose: () => void;
}) {
  const s = t().workspace;
  const [name, setName] = useState('');
  return (
    <div className="mb-1 flex items-center gap-1 rounded-md bg-well px-2 py-1 focus-within:shadow-[inset_0_0_0_1px_var(--accent)]">
      <span title={`${parent}/`} className="max-w-[45%] shrink-0 truncate text-[11px] text-text-tertiary">
        {`${parent.split('/').at(-1)}/`}
      </span>
      <input
        autoFocus
        value={name}
        placeholder={kind === 'dir' ? s.newFolderPlaceholder : s.newFilePlaceholder}
        className="min-w-0 flex-1 bg-transparent text-[12px] text-text-primary outline-none placeholder:text-text-tertiary"
        onChange={(e) => setName(e.target.value)}
        onBlur={onClose}
        onKeyDown={(e) => {
          if (e.key === 'Escape') onClose();
          if (e.key !== 'Enter' || e.nativeEvent.isComposing) return;
          const named = name.trim();
          if (named !== '') onCreate(parent === '' ? named : `${parent}/${named}`);
          onClose();
        }}
      />
    </div>
  );
}
