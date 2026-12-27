import { useEffect, useRef, useState, type ClipboardEvent } from 'react';
import { MAX_ATTACH_BYTES } from '@/app/config/attachments';
import { t } from '@/shared/i18n/t';
import { useButlerOpen } from '@/shared/state/butler';
import { useCurrentOverlay } from '@/shared/state/overlays';
import { forgetLocalPreview, rememberLocalPreview } from '@/shared/state/localPreviews';
import { withAttachmentIds } from '../data/attachmentNames';
import { pasteFiles } from '../data/clipboardFiles';
import { useFileDrop } from './useFileDrop';

/** `kept`: the files of a message that was half written before. */
export function useComposerAttachments(kept: () => readonly File[]) {
  const [files, setFiles] = useState(kept);
  const [attachError, setAttachError] = useState<string>();
  const [pastes, setPastes] = useState(0);
  const fileInputRef = useRef<HTMLInputElement>(null);
  const alive = useRef(true);
  useEffect(() => {
    alive.current = true;
    return () => {
      alive.current = false;
    };
  }, []);
  const addFiles = (picked: ArrayLike<File> | readonly File[] | null) => {
    if (picked === null) return;
    setAttachError(undefined);
    const accepted: File[] = [];
    for (const file of Array.from(picked)) {
      if (file.size > MAX_ATTACH_BYTES) setAttachError(t().chat.composer.attachTooBig);
      else accepted.push(file);
    }
    // Each gets its staging id (two `image.png` drops, now or in a later
    // message, must never share a file on disk), and each picture starts
    // decoding now: the thumbnail, and the echo after submit, read it.
    const named = withAttachmentIds(accepted);
    for (const file of named) void rememberLocalPreview(file.name, file);
    if (named.length > 0) setFiles((prev) => [...prev, ...named]);
    if (fileInputRef.current) fileInputRef.current.value = '';
  };
  // Drafts can be prepared while a reply runs, just like typing a follow-up.
  // On a call, or with Settings over the chat, what is dropped is for those: a
  // dropped file is read once.
  const calling = useButlerOpen();
  const covered = useCurrentOverlay() !== null;
  const { dragging, reading } = useFileDrop(addFiles, !calling && !covered, setAttachError);
  const onPaste = (event: ClipboardEvent<HTMLTextAreaElement>) => {
    setPastes((count) => count + 1);
    void pasteFiles(event, (picked) => {
      if (alive.current) addFiles(picked);
    }, (message) => {
      if (alive.current) setAttachError(message);
    })
      .catch((error) => {
        if (alive.current) setAttachError(`Could not paste attachment: ${String(error)}`);
      })
      .finally(() => {
        if (alive.current) setPastes((count) => count - 1);
      });
  };
  const removeFile = (index: number) => {
    const gone = files[index];
    if (gone === undefined) return;
    forgetLocalPreview(gone.name);
    setFiles((prev) => prev.filter((file) => file !== gone));
  };
  return {
    files,
    setFiles,
    removeFile,
    attachError,
    fileInputRef,
    addFiles,
    dragging,
    onPaste,
    pending: reading || pastes > 0,
  };
}
