'use client';
// The picture in the form of a profile (Profiles page) or an agent (there and in
// Settings): a photo, or a character made of a colour, a body (Regent's
// household, then drawings of your own, then "Draw your own") and a face.
// Nothing is kept before the form is saved (usePictureDraft).
import { type ReactNode, useId, useRef, useState } from 'react';
import { t } from '@/shared/i18n/t';
import { Button } from '@/shared/ui/Button';
import { type Owner, useDrawings } from '@/shared/state/agentLooks';
import { AgentCharacter } from '@/shared/ui/shades/AgentCharacter';
import { PictureView } from '@/shared/ui/shades/NamedPicture';
import { COLORS, FACES, SHAPES, defaultLook, isDrawn, isPhoto, type Drawn, type Look } from '@/shared/ui/shades/characters';
import { CharacterDrawer } from '@/features/settings/presentation/CharacterDrawer';
import { PHOTO_TYPES, usePhotoPick } from '@/features/settings/viewmodels/usePhotoPick';
import type { PictureDraft } from '@/features/settings/viewmodels/usePictureDraft';

const keys = <T extends object>(o: T) => Object.keys(o) as Array<keyof T>;

function Choices({ label, children }: { label: string; children: ReactNode }) {
  return (
    <div role="group" aria-label={label}>
      <p className="mb-1 text-xs font-medium text-text-tertiary">{label}</p>
      <div className="flex flex-wrap gap-1">{children}</div>
    </div>
  );
}

/** One choice: 28px at least, the desktop's default control size. */
function Option({ label, on, onClick, children }: { label: string; on: boolean; onClick: () => void; children: ReactNode }) {
  return (
    <button
      type="button"
      title={label}
      aria-label={label}
      aria-pressed={on}
      onClick={onClick}
      className={`grid min-h-7 min-w-7 place-items-center rounded-md p-1 transition-colors ${
        on ? 'bg-sel ring-1 ring-accent' : 'hover:bg-hover'
      }`}
    >
      {children}
    </button>
  );
}

interface LookProps {
  readonly look: Look;
  /** `null`: back to none. */
  readonly onPick: (look: Look | null) => void;
}

function LookPanel({ look, onPick }: LookProps) {
  const s = t().settings.agents.look;
  const drawings = useDrawings();
  const [drawing, setDrawing] = useState<{ editing?: Drawn } | null>(null);
  if (drawing !== null) {
    const { editing } = drawing;
    return (
      <CharacterDrawer
        look={look}
        onPick={onPick}
        editing={editing}
        initial={editing === undefined ? undefined : drawings[editing]}
        onDone={() => setDrawing(null)}
      />
    );
  }
  const pick = (patch: Partial<Look>) => () => onPick({ ...look, ...patch });
  const drawn = isDrawn(look.shape) ? (look.shape as Drawn) : null;
  return (
    <div className="space-y-3">
      <Choices label={s.color}>
        {keys(COLORS).map((c) => (
          <Option key={c} label={s.colors[c]} on={look.color === c} onClick={pick({ color: c })}>
            <span className="size-[18px] rounded-full" style={{ background: COLORS[c] }} />
          </Option>
        ))}
      </Choices>
      <Choices label={s.character}>
        {keys(SHAPES).map((shape) => (
          <Option key={shape} label={s.shapes[shape]} on={look.shape === shape} onClick={pick({ shape })}>
            <AgentCharacter look={{ ...look, shape }} px={2} alive />
          </Option>
        ))}
        {(Object.keys(drawings) as Drawn[]).map((id) => (
          <Option key={id} label={s.drawing} on={look.shape === id} onClick={pick({ shape: id })}>
            <AgentCharacter look={{ ...look, shape: id }} px={2} alive />
          </Option>
        ))}
        <Option label={s.draw} on={false} onClick={() => setDrawing({})}>
          <span className="grid size-7 place-items-center rounded-md border border-dashed border-stroke-primary text-base text-text-secondary">
            +
          </span>
        </Option>
      </Choices>
      {drawn !== null ? (
        <button type="button" onClick={() => setDrawing({ editing: drawn })} className="text-xs text-accent-hover hover:underline">
          {s.edit}
        </button>
      ) : (
        <Choices label={s.face}>
          {keys(FACES).map((face) => (
            <Option key={face} label={s.faces[face]} on={look.face === face} onClick={pick({ face })}>
              <AgentCharacter look={{ ...look, face }} px={2} alive />
            </Option>
          ))}
        </Choices>
      )}
    </div>
  );
}

/** The picture and the ways to change it: a photo (picked, dropped or pasted)
 * or a character, whose choices open underneath. */
export function AgentLookPicker({ owner, name, picture }: { owner: Owner; name: string; picture: PictureDraft }) {
  const s = t().settings.agents.look;
  const { picked, pick } = picture;
  const [choosing, setChoosing] = useState(false);
  const photo = usePhotoPick((chosen) => {
    setChoosing(false);
    pick(chosen);
  });
  const input = useRef<HTMLInputElement>(null);
  const panel = useId();
  const look = picked === undefined || isPhoto(picked) ? defaultLook(name) : picked;
  return (
    <div role="group" aria-label={s.title}>
      <div className="flex items-baseline justify-between gap-3">
        <p className="text-sm font-medium text-text-primary">{s.title}</p>
        {picked !== undefined && (
          <button type="button" className="cursor-pointer rounded-sm text-xs text-text-secondary hover:text-text-primary hover:underline" onClick={() => pick(null)}>
            {s.remove}
          </button>
        )}
      </div>
      <div className="mt-1.5 flex items-center gap-4">
        <span
          className={`grid size-26 shrink-0 place-items-center rounded-xl bg-well transition-shadow ${
            photo.dragging ? 'shadow-[inset_0_0_0_2px_var(--accent)]' : ''
          }`}
        >
          <PictureView owner={owner} name={name} picked={picked} px={6} alive centred />
        </span>
        <div className="min-w-0">
          <div className="flex flex-wrap gap-2">
            <Button variant="secondary" size="sm" onClick={() => input.current?.click()}>
              {s.photo}
            </Button>
            <Button variant="secondary" size="sm" aria-expanded={choosing} aria-controls={panel} onClick={() => setChoosing(!choosing)}>
              {s.pickCharacter}
            </Button>
          </div>
          <p className="mt-2 text-xs text-text-tertiary">{photo.dragging ? s.dropHere : s.hint}</p>
          {photo.problem !== undefined && (
            <p role="alert" className="mt-1 text-xs text-danger">
              {photo.problem}
            </p>
          )}
        </div>
        <input
          ref={input}
          hidden
          type="file"
          accept={PHOTO_TYPES}
          onChange={(e) => {
            photo.take(e.target.files);
            e.target.value = '';
          }}
        />
      </div>
      <div id={panel} hidden={!choosing} className="mt-3 rounded-xl bg-well p-3.5">
        {choosing && <LookPanel look={look} onPick={pick} />}
      </div>
    </div>
  );
}
