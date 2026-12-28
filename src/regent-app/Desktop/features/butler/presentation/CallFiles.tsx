'use client';
// What you are about to ask Regent about on a call: the pictures and files that
// wait over the bar until you speak, and the page's answer to one held over it.
import { removeCallFile, useCallFiles } from '@/features/butler/data/callFiles';
import { AttachmentChip } from '@/features/chat/presentation/composer/AttachmentChip';
import { t } from '@/shared/i18n/t';

export function CallFiles({ typing, dragging }: {
  /** The box you type in is open, and stands where these would. */
  typing: boolean;
  dragging: boolean;
}) {
  const s = t().butler.files;
  const { files, problem } = useCallFiles();
  return (
    <>
      {dragging && (
        <div className="call-drop pop-page">
          <p>{s.drop}</p>
        </div>
      )}
      <div role="status" className="sr-only">{files.length > 0 ? s.waiting(files.length) : ''}</div>
      {(files.length > 0 || problem !== undefined) && (
        <div data-over={typing || undefined} className="call-files glass-bar">
          {files.map((file) => (
            <AttachmentChip key={file.name} file={file} removeLabel={t().chat.composer.attachRemove} onRemove={() => removeCallFile(file.name)} />
          ))}
          {problem !== undefined && <span role="alert" className="px-1.5 text-xs whitespace-pre-line text-danger">{problem}</span>}
        </div>
      )}
    </>
  );
}

/** Opens the computer's own window to choose files. */
export function pickFiles(onFiles: (files: readonly File[]) => void): void {
  const input = document.createElement('input');
  input.type = 'file';
  input.multiple = true;
  input.onchange = () => onFiles(Array.from(input.files ?? []));
  input.click();
}
