'use client';
// What the user sent: a quiet right-aligned block, its files as chips above it,
// Copy and Edit under it. Editing happens in place, so it is plain which
// message is being changed.
import { useContext, useState } from 'react';
import { t } from '@/shared/i18n/t';
import { attachmentLabel, baseName } from '@/shared/kernel/attachmentName';
import { isImageName } from '@/shared/kernel/imageRef';
import type { TranscriptItem } from '@/shared/kernel/transcript';
import { localPreview } from '@/shared/state/localPreviews';
import { EditTurn } from '@/shared/ui/EditTurn';
import { PaperclipIcon, WorktreeIcon } from '@/shared/ui/icons';
import { PencilIcon } from '@/shared/ui/iconsShell';
import { RegentImage } from '@/shared/ui/markdown/RegentImage';
import { CopyTurn, TurnButton, TurnRow } from '@/shared/ui/TurnRow';
import { TurnToolsContext } from '@/shared/ui/turnTools';

type Sent = Extract<TranscriptItem, { kind: 'user' }>;

/** What went along with a message, as chips above it. */
export function SentFiles({ item }: { item: Sent }) {
  const attachments = item.attachments ?? [];
  const chips = [
    // An image the user sent IS the message half the time — show the picture,
    // not its file name. The name is all the transcript keeps, which is
    // enough: `image.get` resolves it inside this session's staging folder,
    // and a picture the window still holds (any format it decoded, AVIF
    // too) shows from its local preview. `ref` is the staged name or path;
    // `name` what a person reads (no staging id).
    ...attachments.map((ref) => ({
      ref,
      name: attachmentLabel(ref),
      editor: false,
      image: isImageName(ref) || localPreview(ref) !== undefined,
    })),
    ...(item.context === undefined
      ? []
      : [{ ref: item.context, name: item.context, editor: true, image: false }]),
  ];
  if (chips.length === 0) return null;
  return (
    <ul className="flex max-w-[70%] flex-wrap justify-end gap-1">
      {chips.map((chip, index) =>
        chip.image ? (
          <li
            // The base name is the same before and after staging swaps
            // the name for its path, so the picture is not remounted.
            key={`${baseName(chip.ref)}-${index}`}
            title={chip.name}
            // *:my-0: the picture's markdown margin would leave a gap
            // inside this frame.
            className="max-w-[14rem] overflow-hidden rounded-md border border-border-subtle *:my-0"
          >
            {/* Until staged there is no file to ask the deacon for. */}
            <RegentImage src={chip.ref} alt={chip.name} pending={item.staging === true} capped />
          </li>
        ) : (
          <li
            key={`${chip.ref}-${index}`}
            title={chip.name}
            // Capped, not full-bleed: a long PDF name stretched the chip
            // across the whole column and read as a second message.
            className="flex max-w-[16rem] items-center gap-1.5 rounded-md bg-well px-2 py-1 text-[11px] text-text-secondary"
          >
            {chip.editor ? (
              <WorktreeIcon className="size-3 shrink-0 text-text-tertiary" />
            ) : (
              <PaperclipIcon className="size-3 shrink-0 text-text-tertiary" />
            )}
            <span className="truncate">{chip.name}</span>
          </li>
        ),
      )}
    </ul>
  );
}

export function UserMessage({ item, at }: { item: Sent; at: number }) {
  const tools = useContext(TurnToolsContext);
  const [editing, setEditing] = useState<'no' | 'yes' | 'left'>('no');
  return (
    <div className="flex flex-col items-end gap-1">
      <SentFiles item={item} />
      {/* An attachment-only message has no words — don't paint an empty bubble. */}
      {item.text !== '' && editing !== 'yes' && (
        <p dir="auto" className="max-w-[80%] whitespace-pre-wrap break-words rounded-2xl rounded-br-xs bg-jet px-3.75 py-2.5 text-on-jet">
          {item.text}
        </p>
      )}
      {editing === 'yes' && (
        <EditTurn
          text={item.text}
          onSend={(text) => {
            setEditing('no');
            tools?.edit(at, text);
          }}
          onCancel={() => setEditing('left')}
        />
      )}
      {item.text !== '' && editing !== 'yes' && (
        <TurnRow quiet end>
          <CopyTurn text={item.text} />
          {tools?.ready === true && tools.mine(item.text) && (
            // Left without a change: the keyboard stands on Edit again.
            <TurnButton label={t().chat.turn.edit} focus={editing === 'left'} onClick={() => setEditing('yes')}>
              <PencilIcon />
            </TurnButton>
          )}
        </TurnRow>
      )}
    </div>
  );
}
