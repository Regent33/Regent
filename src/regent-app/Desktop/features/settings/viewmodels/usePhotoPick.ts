'use client';
// A photo from this computer for a form: picked, dropped on the window, or
// pasted. It is shown as it is; the engine cuts and shrinks it when it is saved.
import { useEffect, useRef, useState } from 'react';
import { MAX_ATTACH_BYTES } from '@/app/config/attachments';
import { useFileDrop } from '@/features/chat/viewmodels/useFileDrop';
import { t } from '@/shared/i18n/t';
import type { Photo } from '@/shared/ui/shades/characters';

/** What the engine can read (dispatcher/image_preview.rs). */
export const PHOTO_TYPES = 'image/png,image/jpeg,image/webp,image/gif,image/bmp';

/** Its type. One dropped on the window arrives with a name only (nativeFileDrop). */
export function photoType({ name, type }: Pick<File, 'name' | 'type'>): string | undefined {
  const ending = /\.(\w+)$/.exec(name)?.[1].toLowerCase();
  const said = type !== '' ? type : `image/${ending === 'jpg' ? 'jpeg' : ending}`;
  return PHOTO_TYPES.split(',').find((known) => known === said);
}

const read = (file: Blob): Promise<string> =>
  new Promise((resolve, reject) => {
    const reader = new FileReader();
    reader.onload = () => resolve(String(reader.result));
    reader.onerror = () => reject(reader.error);
    reader.readAsDataURL(file);
  });

export function usePhotoPick(onPick: (photo: Photo) => void) {
  const [problem, setProblem] = useState<string>();
  const take = (files: ArrayLike<File> | null) => {
    const file = files?.[0];
    if (file === undefined) return;
    const type = photoType(file);
    const s = t().settings.agents.look;
    const wrong = type === undefined ? s.notPhoto : file.size > MAX_ATTACH_BYTES ? s.tooBig : undefined;
    setProblem(wrong);
    if (wrong !== undefined) return;
    void read(new Blob([file], { type })).then(
      (photo) => onPick({ photo }),
      (error) => setProblem(String(error)),
    );
  };
  const { dragging } = useFileDrop(take, true, setProblem);
  const latest = useRef(take);
  latest.current = take;
  useEffect(() => {
    const paste = (event: ClipboardEvent) => {
      const files = event.clipboardData?.files;
      if (files === undefined || files.length === 0) return;
      event.preventDefault();
      latest.current(files);
    };
    window.addEventListener('paste', paste);
    return () => window.removeEventListener('paste', paste);
  }, []);
  return { take, dragging, problem };
}
