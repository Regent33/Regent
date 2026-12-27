'use client';
// "Old chats" on Settings, Chat: one quiet row, and under it whatever step the
// import is at. Everything it does can be taken back.
import { useState } from 'react';
import { t } from '@/shared/i18n/t';
import { Button } from '@/shared/ui/Button';
import { ErrorState } from '@/shared/ui/ErrorState';
import { ImportChatList } from '@/features/settings/presentation/ImportChatList';
import { type ChatImport, useChatImport } from '@/features/settings/viewmodels/useChatImport';
import type { LeftOut, ToolId } from '@/features/settings/domain/chatImport';

const TOOLS: readonly ToolId[] = ['claude-code', 'codex'];
const FILES_SHOWN = 5;

/** Removing takes a second click, as deleting a chat does. */
function TakeBack({ chats, onUndo }: { chats: number; onUndo: () => void }) {
  const s = t().settings.importChats;
  const [asking, setAsking] = useState(false);
  if (!asking) return <Button variant="textStrong" size="sm" onClick={() => setAsking(true)}>{s.undo}</Button>;
  return (
    <span role="group" aria-label={s.undo} className="flex flex-wrap items-center gap-2">
      <span className="text-[13px] text-text-primary">{s.undoAsk(chats)}</span>
      <Button variant="danger" size="sm" onClick={onUndo}>{s.undoYes}</Button>
      <Button variant="ghost" size="sm" onClick={() => setAsking(false)}>{s.undoNo}</Button>
    </span>
  );
}

function Files({ files }: { files: readonly LeftOut[] }) {
  const s = t().settings.importChats;
  if (files.length === 0) return null;
  const more = files.length - FILES_SHOWN;
  return (
    <div className="mt-2 text-xs text-text-secondary">
      <p>{s.leftOut(files.length)}</p>
      <ul className="mt-1 list-disc space-y-0.5 pl-4 [overflow-wrap:anywhere]">
        {files.slice(0, FILES_SHOWN).map(({ file, why }) => <li key={file}>{file}: {why}</li>)}
        {more > 0 && <li>{s.andMore(more)}</li>}
      </ul>
    </div>
  );
}

function Step({ vm }: { vm: ChatImport }) {
  const s = t().settings.importChats;
  const { step, listing, progress, report, undone } = vm;
  const tool = s.tools[vm.tool];
  const done = <Button variant="ghost" size="sm" onClick={vm.close}>{s.done}</Button>;
  if (step === 'looking') return <p role="status" className="mt-3 text-[13px] text-text-secondary">{s.looking(tool)}</p>;
  if (step === 'choosing' && listing.chats.length === 0) {
    return (
      <>
        <p className="mt-3 text-[13px] text-text-secondary">{s.none(tool)}</p>
        <Files files={listing.leftOut} />
      </>
    );
  }
  if (step === 'choosing') {
    return (
      <>
        {listing.undo > 0 && (
          <div className="mt-3 flex flex-wrap items-center gap-x-1 text-[13px] text-text-secondary">
            <span>{s.undoable(listing.undo)}</span>
            <TakeBack chats={listing.undo} onUndo={vm.undo} />
          </div>
        )}
        <ImportChatList key={vm.tool} chats={listing.chats} onCopy={vm.copy} onClose={vm.close} />
        <Files files={listing.leftOut} />
      </>
    );
  }
  if (step === 'copying' || step === 'undoing') {
    const share = progress.total === 0 ? 0 : Math.round((progress.done / progress.total) * 100);
    return (
      <div className="mt-3">
        <p className="text-[13px] text-text-primary tabular-nums">
          {step === 'copying' ? s.copying(progress.done, progress.total) : t().ui.loading}
        </p>
        {step === 'copying' && (
          <>
            <div role="progressbar" aria-label={s.title} aria-valuenow={share} aria-valuemin={0} aria-valuemax={100} className="mt-2 h-1.5 overflow-hidden rounded-full bg-well">
              <div className="h-full origin-left rounded-full bg-accent-fill transition-transform" style={{ transform: `scaleX(${share / 100})` }} />
            </div>
            <p className="mt-2 text-xs text-text-tertiary">{s.goesOn}</p>
          </>
        )}
      </div>
    );
  }
  if (step === 'copied' && report !== undefined) {
    return (
      <div className="mt-3">
        <p role="status" className="text-[13px] text-text-primary">
          {s.copied(report.added)} {report.updated > 0 && s.updated(report.updated)}
        </p>
        <Files files={report.leftOut} />
        <div className="mt-2 -ml-2.75 flex flex-wrap items-center gap-1">
          {done}
          {report.added > 0 && <TakeBack chats={report.added} onUndo={vm.undo} />}
        </div>
      </div>
    );
  }
  if (step === 'undone' && undone !== undefined) {
    return (
      <div className="mt-3 flex flex-wrap items-center gap-1">
        <p role="status" className="text-[13px] text-text-primary">
          {s.undone(undone.removed)} {undone.kept > 0 && s.kept(undone.kept)}
        </p>
        {done}
      </div>
    );
  }
  return null;
}

export function ImportChatsPanel({ vm }: { vm: ChatImport }) {
  const s = t().settings.importChats;
  const busy = vm.step === 'copying' || vm.step === 'undoing';
  return (
    <section aria-label={s.title} className="mt-6 border-t border-stroke-tertiary pt-5">
      <div className="flex flex-wrap items-start justify-between gap-x-5 gap-y-3">
        <div className="min-w-60 flex-1">
          <h3 className="text-[15px] font-[620] text-text-primary">{s.title}</h3>
          <p className="mt-1 max-w-[60ch] text-[13px] text-text-secondary">{s.hint}</p>
        </div>
        <div className="flex shrink-0 gap-2">
          {TOOLS.map((tool) => (
            <Button key={tool} size="sm" variant="secondary" disabled={busy} aria-pressed={vm.step !== 'closed' && vm.tool === tool} onClick={() => vm.look(tool)}>
              {s.tools[tool]}
            </Button>
          ))}
        </div>
      </div>
      {vm.error !== undefined && <ErrorState compact description={vm.error} />}
      <Step vm={vm} />
    </section>
  );
}

export const ImportChats = () => <ImportChatsPanel vm={useChatImport()} />;
