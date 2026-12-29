'use client';
// The files an answer made, as cards under it: a clip or a sound plays right
// there, anything else opens in the same big preview as on the Artifacts page.
import { useState } from 'react';
import { t } from '@/shared/i18n/t';
import type { MadeFile } from '@/shared/kernel/transcript';
import { Button } from '@/shared/ui/Button';
import { RunCode } from '@/shared/ui/markdown/runCode';
import { Overlay, Pane } from '@/shared/ui/Overlay';
import { useEscape } from '@/shared/ui/useEscape';
import { usePresence } from '@/shared/ui/usePresence';
import { fileUrl } from '../data/artifactFile';
import { cardsFor } from '../domain/made';
import { kindFor } from '../domain/things';
import { sizeText } from '../domain/views';
import { ArtifactDetail } from './ArtifactDetail';
import { kindText, signOf } from './kindSign';
import './preview/sound.css';

const SHOWN = 6;

function Card({ file, onOpen }: { file: MadeFile; onOpen: () => void }) {
  const about = kindFor(file.name);
  const Sign = signOf(about);
  const [gone, setGone] = useState(false);
  return (
    <button
      type="button"
      onClick={onOpen}
      className="group flex w-full min-w-0 cursor-pointer items-center gap-3 rounded-xl bg-paper p-2 pr-3.5 text-left shadow-[inset_0_0_0_1px_var(--stroke-secondary)] transition-[scale] duration-150 ease-[var(--ease-pop)] active:scale-[0.985] motion-reduce:transition-none"
    >
      <span className="card-paper grid size-11 shrink-0 place-items-center overflow-hidden rounded-lg text-text-secondary">
        {about.shelf === 'pictures' && !gone ? (
          <img src={fileUrl(file.rel)} alt="" className="size-full object-cover" onError={() => setGone(true)} />
        ) : (
          <Sign className="size-5.5" strokeWidth={1.4} />
        )}
      </span>
      <span className="min-w-0 flex-1">
        <b className="block truncate text-[13.5px] font-semibold text-text-primary" title={file.name}>
          {file.name}
        </b>
        <span className="block truncate text-xs text-text-tertiary">
          {kindText(about.kind)}, {sizeText(file.bytes)}
        </span>
      </span>
      <span className="shrink-0 text-xs font-medium text-text-secondary group-hover:text-text-primary">{t().artifacts.preview}</span>
    </button>
  );
}

/** A player over the card. When this window can't play it, the card alone: its preview says why. */
function Clip({ file, onOpen }: { file: MadeFile; onOpen: () => void }) {
  const [failed, setFailed] = useState(false);
  const player = {
    src: fileUrl(file.rel),
    controls: true,
    preload: 'metadata',
    controlsList: 'nodownload',
    'aria-label': file.name,
    onError: () => setFailed(true),
  } as const;
  return (
    <div className="grid gap-2">
      {failed ? null : kindFor(file.name).kind === 'Sound' ? (
        <audio {...player} className="sound-player w-full" />
      ) : (
        // A fixed shape, so the chat doesn't jump when the clip says how big it is.
        <video {...player} playsInline className="aspect-video w-full rounded-xl bg-jet object-contain" />
      )}
      <Card file={file} onOpen={onOpen} />
    </div>
  );
}

function Preview({ file, closing, onClose }: { file: MadeFile; closing: boolean; onClose: () => void }) {
  useEscape(onClose);
  return (
    <Overlay label={file.name} closeLabel={t().artifacts.close} onClose={onClose} closing={closing} wide>
      <Pane className="m-2 flex flex-col">
        {/* A file is read here, not run: its commands get no Run button. */}
        <RunCode value={undefined}>
          <ArtifactDetail file={{ ...file, slug: file.rel }} />
        </RunCode>
      </Pane>
    </Overlay>
  );
}

export function MadeFiles({ files, text }: { files: readonly MadeFile[]; text: string }) {
  const s = t().artifacts;
  const [all, setAll] = useState(false);
  const [open, setOpen] = useState<MadeFile>();
  const { shown, closing } = usePresence(open);
  const cards = cardsFor(files, text);
  if (cards.length === 0) return null;
  return (
    <>
      <ul aria-label={s.fromAnswer} className="mt-3.5 grid grid-cols-[repeat(auto-fill,minmax(min(100%,18rem),1fr))] items-end gap-2">
        {cards.slice(0, all ? undefined : SHOWN).map((file) => {
          const View = kindFor(file.name).shelf === 'clips' ? Clip : Card;
          return (
            <li key={file.rel} className={View === Clip ? 'col-span-full max-w-xl' : 'min-w-0'}>
              <View file={file} onOpen={() => setOpen(file)} />
            </li>
          );
        })}
      </ul>
      {cards.length > SHOWN && !all && (
        <Button variant="ghost" size="sm" className="mt-1.5" onClick={() => setAll(true)}>
          {s.showAll} ({cards.length})
        </Button>
      )}
      {shown !== undefined && <Preview file={shown} closing={closing} onClose={() => setOpen(undefined)} />}
    </>
  );
}
