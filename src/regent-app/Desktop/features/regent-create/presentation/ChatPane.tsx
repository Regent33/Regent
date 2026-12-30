'use client';
// A project's conversation: what was said, and the prompt box to ask for a
// change. It is an ordinary session whose turns the page words for the model
// (domain/prompt.ts); what shows here is what the person said, and the
// project tool in words (domain/chatEvents.ts).
import { useState } from 'react';
import { t } from '@/shared/i18n/t';
import { EmptyState } from '@/shared/ui/EmptyState';
import { Transcript } from '@/shared/ui/Transcript';
import { shownItems } from '@/features/regent-create/domain/chatEvents';
import type { CreateChat } from '@/features/regent-create/viewmodels/useCreateChat';
import { PromptBox } from './PromptBox';

/** `opening`: the project is still loading, so its history is too; an empty
 * thread then is not yet known to be empty. */
export function ChatPane({ chat, opening }: { chat: CreateChat; opening: boolean }) {
  const s = t().create;
  const [text, setText] = useState('');
  const items = shownItems(chat.state.items, s.tool);
  const send = (files: readonly File[]) => {
    const brief = text.trim();
    if (brief === '' || chat.state.busy) return;
    setText('');
    chat.submit(brief, undefined, files);
  };
  return (
    <div className="flex h-full min-h-0 flex-col">
      <div className="min-h-0 flex-1 overflow-y-auto overflow-x-hidden">
        {items.length === 0 ? (
          !opening && <EmptyState title={s.chatEmpty} />
        ) : (
          // The transcript pads itself 24px; the panes' gutter is 16.
          <div className="-mx-2">
            <Transcript
              items={items}
              busy={chat.state.busy}
              onApproval={chat.respondApproval}
              onQuestion={chat.respondQuestion}
            />
          </div>
        )}
      </div>
      <div className="shrink-0 p-4 pt-2">
        {/* One placeholder in every state: the start one wrapped to three lines here. */}
        <PromptBox
          variant="pane"
          value={text}
          onChange={setText}
          onSubmit={send}
          placeholder={s.promptEdit}
          busy={chat.state.busy}
          onStop={chat.stop}
        />
      </div>
    </div>
  );
}
