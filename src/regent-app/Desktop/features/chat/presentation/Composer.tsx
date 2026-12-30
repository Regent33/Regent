'use client';
import { Button } from '@/shared/ui/Button';
import { PaperclipIcon } from '@/shared/ui/icons';
import { ComposerShades } from './composer/ComposerShades';
import { AgentMap } from '@/features/jobs/presentation/AgentMap';
import { useComposer, type ComposerProps } from '../viewmodels/useComposer';
import { AttachmentChip } from './composer/AttachmentChip';
import { PromptInputBar } from './composer/PromptInputBar';
import { SlashMenu } from './composer/SlashMenu';
import { ComposerContext } from './composer/ComposerContext';
import { ComposerActions, EFFORT_PX } from './composer/ComposerActions';
import { Starters } from './composer/Starters';
import { Waiting } from './composer/Waiting';
export type { ComposerProps } from '../viewmodels/useComposer';

export function Composer(props: ComposerProps) {
  const model = useComposer(props);
  const {
    s,
    inputPlaceholder,
    value,
    setText,
    setExpanded,
    clusterWidth,
    textareaRef,
    speech,
    slash,
    onKeyDown,
    files,
    removeFile,
    attachError,
    fileInputRef,
    addFiles,
    dragging,
    onPaste,
  } = model;
  return (
    <div data-composer className="relative mx-auto w-full max-w-192 px-6">
      {dragging && (
        <div className="pointer-events-none fixed inset-0 z-50 flex items-center justify-center bg-bg/70 pop-scrim">
          <div className="rounded-2xl border-2 border-dashed border-accent bg-surface px-6 py-4 text-sm text-text-secondary">
            {s.dropHint}
          </div>
        </div>
      )}

      {slash.open && (
        <SlashMenu
          items={slash.items}
          selected={slash.selected}
          onPick={slash.accept}
          onClose={slash.dismiss}
        />
      )}

      <ComposerContext />

      {model.pending && (
        <div role="status" className="mb-1.5 px-1 text-xs text-text-tertiary">
          {s.attaching}
        </div>
      )}

      {(files.length > 0 || attachError !== undefined || speech.error !== undefined) && (
        <div className="mb-1.5 flex flex-wrap items-center gap-1.5 px-1">
          {files.map((file, i) => (
            // Names are unique within a draft (see useComposerAttachments).
            <AttachmentChip
              key={file.name}
              file={file}
              removeLabel={s.attachRemove}
              onRemove={() => removeFile(i)}
            />
          ))}
          {attachError !== undefined && (
            <span role="alert" className="whitespace-pre-line text-xs text-danger">
              {attachError}
            </span>
          )}
          {speech.error !== undefined && (
            <button
              type="button"
              className="text-left text-xs text-danger"
              onClick={speech.clearError}
              title={s.micError}
            >
              {speech.error}
            </button>
          )}
        </div>
      )}

      {props.waiting && (
        <Waiting
          items={props.waiting.items}
          writing={props.busy && (value.trim() !== '' || files.length > 0)}
          onTakeBack={props.waiting.takeBack}
          onChosen={() => textareaRef.current?.focus()}
        />
      )}

      {/* Regent's shades stand behind the box's top edge, by the controls;
          isolate keeps them in front of the chat behind the box. They step
          aside for a card that opens over them. */}
      <div data-words className="group/bar relative isolate">
        <PromptInputBar
          value={value}
          onChange={setText}
          onKeyDown={onKeyDown}
          onPaste={onPaste}
          placeholder={inputPlaceholder}
          textareaRef={textareaRef}
          onExpandedChange={setExpanded}
          collapsibleWidth={speech.state === 'idle' ? Math.max(0, (clusterWidth ?? 0) - EFFORT_PX) : 0}
          left={
            <>
              <input
                ref={fileInputRef}
                type="file"
                multiple
                className="hidden"
                onChange={(e) => addFiles(e.target.files)}
              />
              <Button
                variant="ghost"
                size="icon"
                className="shrink-0"
                aria-label={s.attach}
                onClick={() => fileInputRef.current?.click()}
              >
                <PaperclipIcon />
              </Button>
              {/* Background agents working for this chat (features/jobs). */}
              <AgentMap sessionId={props.sessionId} busy={props.busy} />
            </>
          }
          right={<ComposerActions model={model} busy={props.busy} onStop={props.onStop} />}
        />
        <ComposerShades fresh={props.fresh ?? false} />
      </div>
      {props.fresh && (
        <Starters
          onPick={(text) => {
            setText(text);
            textareaRef.current?.focus();
          }}
        />
      )}
    </div>
  );
}
