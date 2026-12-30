'use client';
// One profile of the deck: its picture in the middle of the room above its name,
// however tall the card is, and a pencil in the corner. The one you talk to now
// is the black card.
import { t } from '@/shared/i18n/t';
import { useAppearance } from '@/shared/state/appearance';
import { usePicture } from '@/shared/state/agentLooks';
import { PencilIcon } from '@/shared/ui/iconsShell';
import { Bust } from '@/shared/ui/dots/Bust';
import { MAIN, PictureView } from '@/shared/ui/shades/NamedPicture';
import { personName } from '@/shared/ui/personName';

export const nameOf = (profile: string) => (profile === MAIN ? t().profiles.main : personName(profile));

export function ProfileCard({ name, active, onPress, onEdit }: {
  name: string;
  active: boolean;
  /** Talks to it, or switches to it first. */
  onPress: () => void;
  onEdit: () => void;
}) {
  const s = t().profiles;
  const picked = usePicture('profile', name);
  const portrait = useAppearance('call') === 'face' && name === MAIN && picked === undefined;
  const about = !active ? s.other : name === MAIN ? s.mainAbout : s.activeAbout;
  return (
    <div className={`relative size-full overflow-hidden rounded-xl ${active ? 'card-night' : 'card-paper'}`}>
      <button
        type="button"
        title={active ? s.talk(nameOf(name)) : s.switchTo(nameOf(name))}
        className="group flex size-full cursor-pointer flex-col px-4.5 pt-4.5 pb-4 text-left"
        onClick={onPress}
      >
        <span className="picture-stage transition-[scale] duration-300 ease-[var(--ease-pop)] group-hover:scale-103 motion-reduce:transition-none">
          {portrait ? <Bust className="picture-bust" onPaper={!active} /> : <PictureView owner="profile" name={name} picked={picked} px={14} alive centred />}
        </span>
        <b className={`max-w-full truncate font-[640] tracking-[-0.015em] first-letter:uppercase ${active ? 'text-[26px] leading-tight' : 'text-lg leading-snug'}`}>
          {nameOf(name)}
        </b>
        <span className={`mt-0.5 text-[13px] leading-snug text-pretty ${active ? 'max-w-[34ch] opacity-80' : 'text-text-secondary'}`}>{about}</span>
      </button>
      <button
        type="button"
        title={s.edit(nameOf(name))}
        aria-label={s.edit(nameOf(name))}
        className={`absolute top-2.5 right-2.5 grid size-8 cursor-pointer place-items-center rounded-md ${
          active ? 'text-[#d9d9d4] hover:bg-white/12 hover:text-white' : 'text-text-secondary hover:bg-hover hover:text-text-primary'
        }`}
        onClick={onEdit}
      >
        <PencilIcon className="size-4" />
      </button>
    </div>
  );
}
